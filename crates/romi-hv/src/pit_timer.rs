#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use romi_devices::{Ioapic, IoapicDeliveryMode, IoapicDestinationMode, IoapicIrqMessage, Pit8254};

use crate::traits::{
    InterruptDeliveryMode, InterruptDestinationMode, InterruptInjector, InterruptMessage,
    InterruptTriggerMode,
};

/// ISA IRQ0 is wired to I/O APIC GSI pin 2 per PC/ACPI/MP table convention (`ADR-0009`).
pub const PIT_IRQ0_GSI_PIN: u8 = 2;

const MAX_CATCHUP_PULSES_PER_WAKE: u64 = 16;

/// Converts an [`IoapicIrqMessage`] emitted by [`Ioapic`] into a backend [`InterruptMessage`].
pub fn interrupt_message_from_ioapic(msg: IoapicIrqMessage) -> InterruptMessage {
    InterruptMessage {
        vector: msg.vector,
        destination: msg.destination,
        destination_mode: match msg.destination_mode {
            IoapicDestinationMode::Physical => InterruptDestinationMode::Physical,
            IoapicDestinationMode::Logical => InterruptDestinationMode::Logical,
        },
        delivery_mode: match msg.delivery_mode {
            IoapicDeliveryMode::Fixed => InterruptDeliveryMode::Fixed,
            IoapicDeliveryMode::LowestPriority => InterruptDeliveryMode::LowestPriority,
            IoapicDeliveryMode::Nmi => InterruptDeliveryMode::Nmi,
        },
        trigger_mode: InterruptTriggerMode::Edge,
        level_assert: true,
    }
}

struct PitIrq0Worker {
    pit: Arc<Mutex<Pit8254>>,
    ioapic: Arc<Mutex<Ioapic>>,
    injector: Arc<dyn InterruptInjector>,
    irq0_gsi: u8,
    epoch: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
    wait_lock: Arc<Mutex<()>>,
    waker: Arc<Condvar>,
    pulses_delivered: Arc<AtomicU64>,
    injected_interrupts: Arc<AtomicU64>,
}

impl PitIrq0Worker {
    fn run(&self) {
        while !self.stop.load(Ordering::SeqCst) {
            let seen_epoch = self.epoch.load(Ordering::SeqCst);

            let (edges, next_delay) = {
                let mut pit_guard = self.pit.lock().unwrap_or_else(|e| e.into_inner());
                let edges = pit_guard.take_pending_irq0_edges();
                let delay = pit_guard.next_irq0_delay();
                (edges, delay)
            };

            if edges > 0 {
                let pulses = edges.min(MAX_CATCHUP_PULSES_PER_WAKE);
                for _ in 0..pulses {
                    let msg_opt = {
                        let mut ioapic_guard =
                            self.ioapic.lock().unwrap_or_else(|e| e.into_inner());
                        ioapic_guard.trigger_edge(self.irq0_gsi)
                    };
                    if let Some(msg) = msg_opt {
                        let hv_msg = interrupt_message_from_ioapic(msg);
                        if self.injector.inject_interrupt(hv_msg).is_ok() {
                            self.injected_interrupts.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                    self.pulses_delivered.fetch_add(1, Ordering::SeqCst);
                }
            }

            if self.stop.load(Ordering::SeqCst) {
                break;
            }

            let guard = self.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
            if self.stop.load(Ordering::SeqCst) || self.epoch.load(Ordering::SeqCst) != seen_epoch {
                continue;
            }
            match next_delay {
                Some(delay) => {
                    let _ = self
                        .waker
                        .wait_timeout(guard, delay.max(Duration::from_micros(1)));
                }
                None => {
                    let _ = self.waker.wait(guard);
                }
            }
        }
    }
}

/// Host `"pit-irq0"` timer thread driving Channel 0 IRQ0 edges asynchronously through [`Ioapic`]
/// and [`InterruptInjector`] while guests spin without VM exits.
///
/// Stops and joins cleanly on [`Drop`].
#[derive(Debug)]
pub struct PitIrq0Thread {
    pit: Arc<Mutex<Pit8254>>,
    stop: Arc<AtomicBool>,
    wait_lock: Arc<Mutex<()>>,
    waker: Arc<Condvar>,
    pulses_delivered: Arc<AtomicU64>,
    injected_interrupts: Arc<AtomicU64>,
    join: Option<JoinHandle<()>>,
}

impl PitIrq0Thread {
    /// Spawns the `"pit-irq0"` background thread for `pit` -> `ioapic` pin `irq0_gsi` -> `injector`.
    pub fn spawn(
        pit: Arc<Mutex<Pit8254>>,
        ioapic: Arc<Mutex<Ioapic>>,
        injector: Arc<dyn InterruptInjector>,
        irq0_gsi: u8,
        injected_interrupts: Arc<AtomicU64>,
    ) -> std::io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let wait_lock = Arc::new(Mutex::new(()));
        let waker = Arc::new(Condvar::new());
        let pulses_delivered = Arc::new(AtomicU64::new(0));

        let epoch = {
            let mut pit_guard = pit.lock().unwrap_or_else(|e| e.into_inner());
            pit_guard.set_irq0_waker(Some((Arc::clone(&wait_lock), Arc::clone(&waker))));
            pit_guard.irq0_epoch()
        };

        let worker = PitIrq0Worker {
            pit: Arc::clone(&pit),
            ioapic,
            injector,
            irq0_gsi,
            epoch,
            stop: Arc::clone(&stop),
            wait_lock: Arc::clone(&wait_lock),
            waker: Arc::clone(&waker),
            pulses_delivered: Arc::clone(&pulses_delivered),
            injected_interrupts: Arc::clone(&injected_interrupts),
        };

        let join = std::thread::Builder::new()
            .name("pit-irq0".to_owned())
            .spawn(move || worker.run())?;

        Ok(Self {
            pit,
            stop,
            wait_lock,
            waker,
            pulses_delivered,
            injected_interrupts,
            join: Some(join),
        })
    }

    pub fn pulses_delivered(&self) -> u64 {
        self.pulses_delivered.load(Ordering::SeqCst)
    }

    pub fn injected_interrupts(&self) -> u64 {
        self.injected_interrupts.load(Ordering::SeqCst)
    }

    /// Signals `"pit-irq0"` to stop, clears the waker hook on `Pit8254`, and joins the thread.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        {
            let _guard = self.wait_lock.lock().unwrap_or_else(|e| e.into_inner());
            self.waker.notify_all();
        }
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
        self.pit
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_irq0_waker(None);
    }
}

impl Drop for PitIrq0Thread {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use romi_devices::{FakePitClock, PitClock, PortIoDevice};

    use super::*;
    use crate::mock::MockHypervisor;
    use crate::traits::{Hypervisor, VirtualMachine, VmConfig};

    #[test]
    fn pit_irq0_thread_honors_ioapic_mask_vector_and_joins_on_drop() {
        let clock = Arc::new(FakePitClock::new(0));
        let pit = Arc::new(Mutex::new(Pit8254::with_clock(
            Arc::clone(&clock) as Arc<dyn PitClock>
        )));
        let ioapic = Arc::new(Mutex::new(Ioapic::new()));

        let hv = MockHypervisor::new();
        let vm = hv
            .create_vm_with_config(VmConfig::with_lapic())
            .expect("create mock VM with LAPIC");
        let injector = vm.interrupt_injector();
        let injected_count = Arc::new(AtomicU64::new(0));

        let mut timer = PitIrq0Thread::spawn(
            Arc::clone(&pit),
            Arc::clone(&ioapic),
            injector,
            PIT_IRQ0_GSI_PIN,
            Arc::clone(&injected_count),
        )
        .expect("spawn pit-irq0 thread");

        // Program Channel 0 Mode 2 divisor 11932 while IOAPIC pin 2 is still masked.
        {
            let mut p = pit.lock().unwrap_or_else(|e| e.into_inner());
            p.port_write(3, 1, 0x34);
            p.port_write(0, 1, 11932 & 0xFF);
            p.port_write(0, 1, 11932 >> 8);
        }
        clock.advance_ticks(11932);
        // Trigger a readback/wait-wake pass by reading port 0x40 (syncs clock & detects edge) +
        // rewriting mode keeps deterministic fake-clock test crisp: wait briefly for Condvar cycle.
        {
            let mut p = pit.lock().unwrap_or_else(|e| e.into_inner());
            p.port_write(3, 1, 0x34);
            p.port_write(0, 1, 11932 & 0xFF);
            p.port_write(0, 1, 11932 >> 8);
        }
        std::thread::sleep(Duration::from_millis(30));
        assert!(timer.pulses_delivered() >= 1);
        assert_eq!(timer.injected_interrupts(), 0);
        assert!(vm.drain_pending_interrupts().is_empty());

        // Now unmask IOAPIC pin 2 routed to vector 0x30 and advance clock by 2 periods.
        assert!(ioapic
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_redirection_entry(usize::from(PIT_IRQ0_GSI_PIN), 0x30));
        clock.advance_ticks(11932);
        {
            let mut p = pit.lock().unwrap_or_else(|e| e.into_inner());
            p.port_write(3, 1, 0x34);
            p.port_write(0, 1, 11932 & 0xFF);
            p.port_write(0, 1, 11932 >> 8);
        }

        let deadline = Instant::now() + Duration::from_millis(250);
        while timer.injected_interrupts() == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(timer.injected_interrupts() >= 1);
        let delivered = vm.drain_pending_interrupts();
        assert!(!delivered.is_empty());
        assert!(delivered.iter().all(|&vec| vec == 0x30));

        timer.stop();
        assert!(timer.join.is_none());
    }

    #[test]
    fn pit_irq0_thread_ticks_in_real_time_with_instant_clock() {
        let pit = Arc::new(Mutex::new(Pit8254::new()));
        let ioapic = Arc::new(Mutex::new(Ioapic::new()));
        assert!(ioapic
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_redirection_entry(usize::from(PIT_IRQ0_GSI_PIN), 0x30));

        let hv = MockHypervisor::new();
        let vm = hv
            .create_vm_with_config(VmConfig::with_lapic())
            .expect("create mock VM with LAPIC");
        let injector = vm.interrupt_injector();
        let injected_count = Arc::new(AtomicU64::new(0));

        let timer = PitIrq0Thread::spawn(
            Arc::clone(&pit),
            Arc::clone(&ioapic),
            injector,
            PIT_IRQ0_GSI_PIN,
            Arc::clone(&injected_count),
        )
        .expect("spawn pit-irq0 thread");

        {
            let mut p = pit.lock().unwrap_or_else(|e| e.into_inner());
            p.port_write(3, 1, 0x34);
            p.port_write(0, 1, 11932 & 0xFF);
            p.port_write(0, 1, 11932 >> 8);
        }

        let started = Instant::now();
        while injected_count.load(Ordering::SeqCst) < 5
            && started.elapsed() < Duration::from_millis(500)
        {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(
            injected_count.load(Ordering::SeqCst) >= 5,
            "expected >= 5 real-time IRQ0 ticks in 500ms, got {}",
            injected_count.load(Ordering::SeqCst)
        );
        let vecs = vm.drain_pending_interrupts();
        assert!(vecs.len() >= 5);
        assert!(vecs.iter().all(|&v| v == 0x30));
        drop(timer);
    }
}
