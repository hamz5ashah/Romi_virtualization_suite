#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use romi_devices::uart::{COM1_BASE_PORT, UART_PORT_LEN};
use romi_devices::{
    register_kbd8042, register_pic8259, CmosRtc, FastA20ResetPort92, InMemorySink, Ioapic, Kbd8042,
    MmioBus, MmioDevice, MmioRange, Pic8259, Pit8254, PortIoBus, PortRange, SystemControlPortB,
    Uart16550, CMOS_BASE_PORT, CMOS_PORT_LEN, IOAPIC_DEFAULT_BASE, IOAPIC_MMIO_LEN, PIT_BASE_PORT,
    PIT_PORT_LEN, PORT92_FAST_RESET_PORT, SYSTEM_CONTROL_B_PORT,
};

use crate::error::HvError;
use crate::linux_boot::{prepare_linux_boot, PINNED_CMDLINE};
use crate::memory::{HostMemory, MemoryPermissions};
use crate::pit_timer::{interrupt_message_from_ioapic, PitIrq0Thread, PIT_IRQ0_GSI_PIN};
use crate::regs::{check_sregs_kernel_rules, DescriptorTable, SpecialRegs, StandardRegs};
use crate::traits::{Hypervisor, IoDirection, Vcpu, VirtualMachine, VmConfig, VmExit};

const COM1_DATA: u16 = 0x03F8;
const COM1_LSR: u16 = 0x03FD;
const TEST_EXIT_PORT: u16 = 0x0510;
const DEFAULT_MAX_EXITS: usize = 10_000;

/// Counters collected by [`run_until_halt`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunStats {
    pub pio_in: usize,
    pub pio_out: usize,
}

/// Injects a port `IN` result of `size` bytes (`1`, `2`, or `4`) into the matching slice of `RAX`.
pub fn inject_pio_in_rax(rax: u64, size: u8, value: u32) -> crate::HvResult<u64> {
    match size {
        1 => Ok((rax & !0xFF) | u64::from(value & 0xFF)),
        2 => Ok((rax & !0xFFFF) | u64::from(value & 0xFFFF)),
        4 => Ok(u64::from(value)),
        _ => Err(HvError::BackendFailure {
            code: i32::from(size),
            context: "unsupported PIO IN width in run_until_halt",
        }),
    }
}

/// Attaches a 16550A UART at COM1 (`0x03F8..=0x03FF`) backed by a shared [`InMemorySink`].
pub fn attach_com1_uart(bus: &mut PortIoBus) -> InMemorySink {
    let sink = InMemorySink::new();
    let uart = Uart16550::new(sink.clone());
    let range = PortRange::new(COM1_BASE_PORT, UART_PORT_LEN).expect("valid COM1 range");
    bus.register(range, Box::new(uart))
        .expect("register COM1 UART on PortIoBus");
    sink
}

/// Attaches a shared mutex-wrapped 16550A UART at COM1 (`0x03F8..=0x03FF`) so interrupt callers
/// can inspect `irq_pending()` alongside `PortIoBus` exits.
pub fn attach_shared_com1_uart(
    bus: &mut PortIoBus,
) -> (Arc<Mutex<Uart16550<InMemorySink>>>, InMemorySink) {
    let sink = InMemorySink::new();
    let uart = Arc::new(Mutex::new(Uart16550::new(sink.clone())));
    let range = PortRange::new(COM1_BASE_PORT, UART_PORT_LEN).expect("valid COM1 range");
    bus.register(range, Box::new(Arc::clone(&uart)))
        .expect("register shared COM1 UART on PortIoBus");
    (uart, sink)
}

/// Runs `vcpu` until `VmExit::Hlt`, serving all port-I/O exits through `bus`.
pub fn run_until_halt<V: Vcpu>(vcpu: &mut V, bus: &mut PortIoBus) -> crate::HvResult<RunStats> {
    let mut stats = RunStats::default();
    for _ in 0..DEFAULT_MAX_EXITS {
        match vcpu.run()? {
            VmExit::Pio {
                direction: IoDirection::Out,
                port,
                size,
                value,
            } => {
                bus.write(port, size, value);
                stats.pio_out += 1;
            }
            VmExit::Pio {
                direction: IoDirection::In,
                port,
                size,
                ..
            } => {
                let value = bus.read(port, size);
                let mut regs = vcpu.get_regs()?;
                regs.rax = inject_pio_in_rax(regs.rax, size, value)?;
                vcpu.set_regs(&regs)?;
                stats.pio_in += 1;
            }
            VmExit::Hlt => return Ok(stats),
            VmExit::IoapicEoi { .. } => {
                return Err(HvError::BackendFailure {
                    code: -1,
                    context: "unexpected VmExit::IoapicEoi in run_until_halt",
                });
            }
            VmExit::Shutdown => {
                return Err(HvError::BackendFailure {
                    code: -1,
                    context: "unexpected VmExit::Shutdown in run_until_halt",
                });
            }
            VmExit::Mmio { .. } => {
                return Err(HvError::BackendFailure {
                    code: -1,
                    context: "unexpected VmExit::Mmio in run_until_halt",
                });
            }
            VmExit::Unhandled { reason, .. } => {
                return Err(HvError::BackendFailure {
                    code: i32::try_from(reason).unwrap_or(-1),
                    context: "unexpected VmExit::Unhandled in run_until_halt",
                });
            }
        }
    }

    Err(HvError::BackendFailure {
        code: -1,
        context: "run_until_halt exceeded exit limit",
    })
}

fn configure_real_mode_sregs(vcpu: &mut impl Vcpu) {
    let mut sregs = vcpu.get_sregs().expect("get initial sregs");
    for seg in [
        &mut sregs.cs,
        &mut sregs.ds,
        &mut sregs.es,
        &mut sregs.fs,
        &mut sregs.gs,
        &mut sregs.ss,
    ] {
        seg.base = 0;
        seg.limit = 0xFFFF;
        seg.selector = 0;
        seg.present = true;
        seg.dpl = 0;
        seg.db = false;
        seg.s = true;
        seg.l = false;
        seg.g = false;
        seg.avl = false;
    }
    sregs.cs.type_ = 0x0B;
    sregs.ds.type_ = 0x03;
    sregs.es.type_ = 0x03;
    sregs.fs.type_ = 0x03;
    sregs.gs.type_ = 0x03;
    sregs.ss.type_ = 0x03;
    vcpu.set_sregs(&sregs).expect("set sregs");
}

fn setup_long_mode_page_tables_and_gdt(mem: &HostMemory, pd_mmio_addr: Option<u64>) {
    const PML4_ADDR: u64 = 0x1000;
    const PDPT_ADDR: u64 = 0x2000;
    const PD_LOW_ADDR: u64 = 0x3000;
    const GDT_ADDR: u64 = 0x4000;

    const PTE_PRESENT_RW: u64 = 0x03;
    const PDE_PRESENT_RW_2M: u64 = 0x83;
    const PDE_MMIO_RW_2M: u64 = 0x9B;

    // PML4[0] -> PDPT, PDPT[0] -> PD_LOW, PD_LOW[0..512] -> 512 x 2 MiB pages (0..1 GiB).
    mem.write_at(
        PML4_ADDR as usize,
        &(PDPT_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )
    .expect("write PML4[0]");
    mem.write_at(
        PDPT_ADDR as usize,
        &(PD_LOW_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )
    .expect("write PDPT[0]");
    for i in 0..512_u64 {
        let pde = (i << 21) | PDE_PRESENT_RW_2M;
        mem.write_at(PD_LOW_ADDR as usize + (i as usize) * 8, &pde.to_le_bytes())
            .expect("write PD_LOW entry");
    }

    // Optional PDPT[3] -> PD_MMIO covering 0xFEC0_0000 (IOAPIC) and 0xFEE0_0000 (LAPIC).
    if let Some(pd_mmio) = pd_mmio_addr {
        mem.write_at(
            PDPT_ADDR as usize + 3 * 8,
            &(pd_mmio | PTE_PRESENT_RW).to_le_bytes(),
        )
        .expect("write PDPT[3]");
        mem.write_at(
            pd_mmio as usize + 502 * 8,
            &(0xFEC0_0000_u64 | PDE_MMIO_RW_2M).to_le_bytes(),
        )
        .expect("write PD_MMIO[502] for IOAPIC");
        mem.write_at(
            pd_mmio as usize + 503 * 8,
            &(0xFEE0_0000_u64 | PDE_MMIO_RW_2M).to_le_bytes(),
        )
        .expect("write PD_MMIO[503] for LAPIC");
    }

    // GDT: 0x00 null, 0x08 64-bit code (L=1, DB=0, G=1, P=1, type=0xB), 0x10 data (type=0x3).
    let gdt_entries: [u64; 3] = [
        0x0000_0000_0000_0000,
        0x00AF_9B00_0000_FFFF,
        0x00CF_9300_0000_FFFF,
    ];
    for (idx, entry) in gdt_entries.iter().enumerate() {
        mem.write_at(GDT_ADDR as usize + idx * 8, &entry.to_le_bytes())
            .expect("write GDT entry");
    }
}

fn write_idt_gate_64(mem: &HostMemory, idt_addr: u64, vector: u8, selector: u16, handler: u64) {
    let mut gate = [0_u8; 16];
    let offset_lo = (handler as u16).to_le_bytes();
    let sel_bytes = selector.to_le_bytes();
    let offset_mid = ((handler >> 16) as u16).to_le_bytes();
    let offset_hi = ((handler >> 32) as u32).to_le_bytes();

    gate[0..2].copy_from_slice(&offset_lo);
    gate[2..4].copy_from_slice(&sel_bytes);
    gate[4] = 0; // IST = 0
    gate[5] = 0x8E; // Present | DPL=0 | 64-bit Interrupt Gate
    gate[6..8].copy_from_slice(&offset_mid);
    gate[8..12].copy_from_slice(&offset_hi);

    let entry_addr = idt_addr as usize + usize::from(vector) * 16;
    mem.write_at(entry_addr, &gate)
        .expect("write 64-bit IDT interrupt gate");
}

/// Runs the shared `romi-hv` conformance suite against any [`Hypervisor`] implementation.
pub fn run_conformance_suite<H: Hypervisor>(hv: &H) {
    assert_memory_map_unmap_and_validation(hv);
    assert_register_round_trip(hv);
    assert_serial_com1_pio_and_hlt(hv);
    assert_real_mode_uart_lsr_polling_and_hlt(hv);
    assert_mmio_and_pio_in_exits(hv);
    assert_long_mode_com1_pio_and_hlt(hv);
    assert_mmio_read_write_widths(hv);
    assert_uart_thre_irq_wakes_hlt_and_prints_irq(hv);
    assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick(hv);
}

/// Verifies guest physical memory mapping, overlap/slot validation, unmapping, and remapping.
pub fn assert_memory_map_unmap_and_validation<H: Hypervisor>(hv: &H) {
    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem_a = HostMemory::new_zeroed(4096).expect("allocate 4 KiB page");
    let mem_b = HostMemory::new_zeroed(4096).expect("allocate second 4 KiB page");

    let map0 = vm.map_memory(0, 0x1000, mem_a, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let dup = vm.map_memory(0, 0x8000, mem_b.clone(), MemoryPermissions::READ_WRITE);
    assert_eq!(dup, Err(HvError::SlotAlreadyMapped(0)));

    let overlap = vm.map_memory(1, 0x1800, mem_b.clone(), MemoryPermissions::READ_WRITE);
    assert_eq!(
        overlap,
        Err(HvError::MemoryOverlap {
            guest_addr: 0x1800,
            size: 4096,
        })
    );

    assert_eq!(vm.unmap_memory(99), Err(HvError::SlotNotMapped(99)));
    assert_eq!(vm.unmap_memory(0), Ok(()));

    let remap0 = vm.map_memory(0, 0x2000, mem_b, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(remap0, Ok(()));
}

/// Verifies `set_regs`/`get_regs` and `set_sregs`/`get_sregs` round-trips and duplicate vCPU checks.
pub fn assert_register_round_trip<H: Hypervisor>(hv: &H) {
    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    let map0 = vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    assert_eq!(vcpu.id(), 0);
    assert!(matches!(
        vm.create_vcpu(0),
        Err(HvError::VcpuAlreadyExists(0))
    ));

    let expected_regs = StandardRegs {
        rax: 0x1122_3344_5566_7788,
        rbx: 0xDEAD_BEEF,
        rcx: 42,
        rdx: u64::from(COM1_DATA),
        rsp: 0x0F00,
        rip: 0x0100,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&expected_regs)
        .expect("set_regs should succeed");
    assert_eq!(vcpu.get_regs().expect("get_regs"), expected_regs);

    let mut expected_sregs = vcpu.get_sregs().expect("get initial sregs");
    expected_sregs.cr0 |= 0x1;
    expected_sregs.idt.limit = 0x01FF;
    vcpu.set_sregs(&expected_sregs).expect("set_sregs");
    assert_eq!(vcpu.get_sregs().expect("get_sregs"), expected_sregs);
}

/// Boots a minimal 16-bit x86 machine-code payload that prints `"ROMI\n"` through `PortIoBus` + `Uart16550` and halts.
pub fn assert_serial_com1_pio_and_hlt<H: Hypervisor>(hv: &H) {
    #[rustfmt::skip]
    let payload: &[u8] = &[
        0xBA, 0xF8, 0x03, // mov dx, 0x03f8 (COM1)
        0xB0, b'R',       // mov al, 'R'
        0xEE,             // out dx, al
        0xB0, b'O',       // mov al, 'O'
        0xEE,             // out dx, al
        0xB0, b'M',       // mov al, 'M'
        0xEE,             // out dx, al
        0xB0, b'I',       // mov al, 'I'
        0xEE,             // out dx, al
        0xB0, b'\n',      // mov al, '\n'
        0xEE,             // out dx, al
        0xF4,             // hlt
    ];

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    mem.write_at(0, payload).expect("write payload");
    let map0 = vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    configure_real_mode_sregs(&mut vcpu);
    let init_regs = StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&init_regs).expect("set initial regs");

    let mut bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut bus);
    let stats = run_until_halt(&mut vcpu, &mut bus).expect("run real-mode guest until halt");

    assert_eq!(stats.pio_out, 5);
    assert_eq!(stats.pio_in, 0);
    assert_eq!(sink.snapshot(), b"ROMI\n");
}

/// Boots a 16-bit real-mode guest that prints `"OK\n"` to COM1 via `PortIoBus` + `Uart16550` and halts.
pub fn assert_real_mode_com1_ok_and_hlt<H: Hypervisor>(hv: &H) -> Vec<u8> {
    #[rustfmt::skip]
    let payload: &[u8] = &[
        0xBA, 0xF8, 0x03, // mov dx, 0x03f8 (COM1)
        0xB0, b'O',       // mov al, 'O'
        0xEE,             // out dx, al
        0xB0, b'K',       // mov al, 'K'
        0xEE,             // out dx, al
        0xB0, b'\n',      // mov al, '\n'
        0xEE,             // out dx, al
        0xF4,             // hlt
    ];

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    mem.write_at(0, payload).expect("write payload");
    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM slot 0");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    configure_real_mode_sregs(&mut vcpu);
    vcpu.set_regs(&StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    })
    .expect("set initial regs");

    let mut bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut bus);
    let stats = run_until_halt(&mut vcpu, &mut bus).expect("run real-mode OK guest until halt");
    assert_eq!(stats.pio_out, 3);
    assert_eq!(stats.pio_in, 0);

    let output = sink.snapshot();
    assert_eq!(output, b"OK\n");
    output
}

/// Boots a 16-bit real-mode guest that polls COM1 LSR (`0x03FD`) for `THRE` (`0x20`)
/// before every `OUT` to `0x03F8`, proving `PortIoBus` + `Uart16550` `IN` value injection
/// into `RAX` works identically across hypervisor backends.
pub fn assert_real_mode_uart_lsr_polling_and_hlt<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const MSG_ADDR: usize = 0x0100;

    #[rustfmt::skip]
    let payload: &[u8] = &[
        0xBE, 0x00, 0x01, // 0x0000: mov si, 0x0100
        // next_char:
        0x8A, 0x1C,       // 0x0003: mov bl, byte ptr [si]
        0x84, 0xDB,       // 0x0005: test bl, bl
        0x74, 0x11,       // 0x0007: jz done (0x001A)
        0xBA, 0xFD, 0x03, // 0x0009: mov dx, 0x03FD (COM1 LSR)
        // wait_thre:
        0xEC,             // 0x000C: in al, dx
        0xA8, 0x20,       // 0x000D: test al, 0x20 (THRE)
        0x74, 0xFB,       // 0x000F: jz wait_thre (0x000C)
        0xBA, 0xF8, 0x03, // 0x0011: mov dx, 0x03F8 (COM1 THR)
        0x88, 0xD8,       // 0x0014: mov al, bl
        0xEE,             // 0x0016: out dx, al
        0x46,             // 0x0017: inc si
        0xEB, 0xE9,       // 0x0018: jmp next_char (0x0003)
        // done:
        0xF4,             // 0x001A: hlt
    ];

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    mem.write_at(0, payload).expect("write LSR-polling payload");
    mem.write_at(MSG_ADDR, b"UART\n\0")
        .expect("write NUL-terminated message");
    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM slot 0");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    configure_real_mode_sregs(&mut vcpu);
    vcpu.set_regs(&StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    })
    .expect("set initial regs");

    let mut bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut bus);
    let stats = run_until_halt(&mut vcpu, &mut bus).expect("run UART LSR-polling guest");

    assert_eq!(
        stats.pio_in, 5,
        "guest must poll LSR via IN once per output byte"
    );
    assert_eq!(stats.pio_out, 5);
    let output = sink.snapshot();
    assert_eq!(output, b"UART\n");
    output
}

/// Verifies `PIO IN` plus unmapped `MMIO` write and read exits against the trait.
pub fn assert_mmio_and_pio_in_exits<H: Hypervisor>(hv: &H) {
    #[rustfmt::skip]
    let payload: &[u8] = &[
        0xBA, 0xFD, 0x03, // mov dx, 0x03fd (COM1 LSR)
        0xEC,             // in al, dx
        0xBB, 0x00, 0x90, // mov bx, 0x9000 (unmapped MMIO address)
        0x88, 0x07,       // mov byte ptr [bx], al
        0x8A, 0x07,       // mov al, byte ptr [bx]
        0xBA, 0xF8, 0x03, // mov dx, 0x03f8
        0xEE,             // out dx, al
        0xF4,             // hlt
    ];

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(4096).expect("allocate page");
    mem.write_at(0, payload).expect("write payload");
    let map0 = vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC);
    assert_eq!(map0, Ok(()));

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    configure_real_mode_sregs(&mut vcpu);
    let init_regs = StandardRegs {
        rip: 0x0000,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&init_regs).expect("set initial regs");

    assert_eq!(
        vcpu.run().expect("step 1: in al, dx"),
        VmExit::Pio {
            direction: IoDirection::In,
            port: COM1_LSR,
            size: 1,
            value: 0,
        }
    );
    let mut regs = vcpu.get_regs().expect("get_regs after IN");
    regs.rax = (regs.rax & !0xFF) | 0x60;
    vcpu.set_regs(&regs).expect("inject LSR=0x60");

    assert_eq!(
        vcpu.run().expect("step 2: mmio write"),
        VmExit::Mmio {
            is_write: true,
            addr: 0x9000,
            size: 1,
            value: 0x60,
        }
    );

    assert_eq!(
        vcpu.run().expect("step 3: mmio read"),
        VmExit::Mmio {
            is_write: false,
            addr: 0x9000,
            size: 1,
            value: 0,
        }
    );
    vcpu.complete_mmio_read(0x5A)
        .expect("complete MMIO read with 0x5A");

    assert_eq!(
        vcpu.run().expect("step 4: echo via COM1 out"),
        VmExit::Pio {
            direction: IoDirection::Out,
            port: COM1_DATA,
            size: 1,
            value: 0x5A,
        }
    );

    assert_eq!(vcpu.run().expect("step 5: hlt"), VmExit::Hlt);
}

/// Boots a 64-bit long-mode guest (identity-mapped 2 MiB pages for 1 GiB, GDT, `COM1` `"OK64\n"` + `HLT`)
/// wired through [`PortIoBus`] + [`Uart16550`].
pub fn assert_long_mode_com1_pio_and_hlt<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const PML4_ADDR: u64 = 0x1000;
    const GDT_ADDR: u64 = 0x4000;
    const STUB_ADDR: u64 = 0x4100;
    const STACK_TOP: u64 = 0x6000;

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(6 * 4096).expect("allocate 24 KiB guest RAM");
    setup_long_mode_page_tables_and_gdt(&mem, None);

    #[rustfmt::skip]
    let stub: &[u8] = &[
        0xBA, 0xF8, 0x03, 0x00, 0x00, // mov edx, 0x03F8 (COM1)
        0xB0, b'O',                   // mov al, 'O'
        0xEE,                         // out dx, al
        0xB0, b'K',                   // mov al, 'K'
        0xEE,                         // out dx, al
        0xB0, b'6',                   // mov al, '6'
        0xEE,                         // out dx, al
        0xB0, b'4',                   // mov al, '4'
        0xEE,                         // out dx, al
        0xB0, b'\n',                  // mov al, '\n'
        0xEE,                         // out dx, al
        0xF4,                         // hlt
    ];
    mem.write_at(STUB_ADDR as usize, stub)
        .expect("write 64-bit code stub");

    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map long-mode guest RAM");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let init_sregs = vcpu.get_sregs().expect("get initial sregs");
    let sregs = configure_long_mode_sregs(init_sregs, PML4_ADDR, GDT_ADDR);
    assert_eq!(check_sregs_kernel_rules(&sregs), Ok(()));

    vcpu.set_sregs(&sregs).expect("set 64-bit long-mode sregs");

    let init_regs = StandardRegs {
        rip: STUB_ADDR,
        rsp: STACK_TOP,
        rflags: 0x0002,
        ..StandardRegs::default()
    };
    vcpu.set_regs(&init_regs)
        .expect("set 64-bit long-mode regs");

    let mut bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut bus);
    let stats = run_until_halt(&mut vcpu, &mut bus).expect("run 64-bit long-mode guest until halt");

    assert_eq!(stats.pio_out, 5);
    assert_eq!(stats.pio_in, 0);
    let serial_out = sink.snapshot();
    assert_eq!(serial_out, b"OK64\n");
    serial_out
}

/// Tests 1-, 2-, 4-, and 8-byte MMIO writes (register + immediate) and reads in 64-bit long mode
/// through [`MmioBus`] on both KVM and WHP, returning `"MMIO64\n"`.
pub fn assert_mmio_read_write_widths<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const PML4_ADDR: u64 = 0x1000;
    const GDT_ADDR: u64 = 0x4000;
    const STUB_ADDR: u64 = 0x4100;
    const SCRATCH_ADDR: u64 = 0x5800;
    const STACK_TOP: u64 = 0x6000;
    const MMIO_BASE: u64 = 0x2000_0000;

    #[derive(Debug, Default)]
    struct TestMmioWindow {
        bytes: [u8; 16],
        writes: Vec<(u64, u8, u64)>,
        reads: Vec<(u64, u8)>,
    }

    #[derive(Debug, Clone, Default)]
    struct SharedTestMmioWindow(Arc<Mutex<TestMmioWindow>>);

    impl MmioDevice for SharedTestMmioWindow {
        fn mmio_read(&mut self, offset: u64, size: u8) -> u64 {
            let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
            guard.reads.push((offset, size));
            let mut buf = [0_u8; 8];
            let start = offset as usize;
            let len = usize::from(size).min(8);
            if start.saturating_add(len) <= guard.bytes.len() {
                buf[..len].copy_from_slice(&guard.bytes[start..start + len]);
            }
            u64::from_le_bytes(buf)
        }

        fn mmio_write(&mut self, offset: u64, size: u8, value: u64) {
            let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
            guard.writes.push((offset, size, value));
            let raw = value.to_le_bytes();
            let start = offset as usize;
            let len = usize::from(size).min(8);
            if start.saturating_add(len) <= guard.bytes.len() {
                guard.bytes[start..start + len].copy_from_slice(&raw[..len]);
            }
        }
    }

    let mut vm = hv.create_vm().expect("create_vm should succeed");
    let mem = HostMemory::new_zeroed(6 * 4096).expect("allocate 24 KiB guest RAM");
    setup_long_mode_page_tables_and_gdt(&mem, None);

    #[rustfmt::skip]
    let stub: &[u8] = &[
        0xBF, 0x00, 0x00, 0x00, 0x20,                         // mov edi, 0x2000_0000
        // Writes: widths 1, 2, 4, 8 + immediate 4-byte write
        0xB0, 0x11,                                           // mov al, 0x11
        0x88, 0x07,                                           // mov byte ptr [rdi], al
        0x66, 0xB8, 0x33, 0x22,                               // mov ax, 0x2233
        0x66, 0x89, 0x47, 0x02,                               // mov word ptr [rdi + 2], ax
        0xB9, 0x77, 0x66, 0x55, 0x44,                         // mov ecx, 0x4455_6677
        0x89, 0x4F, 0x04,                                     // mov dword ptr [rdi + 4], ecx
        0x49, 0xB8, 0xFF, 0xEE, 0xDD, 0xCC, 0xBB, 0xAA, 0x99, 0x88, // mov r8, 0x8899AABBCCDDEEFF
        0x4C, 0x89, 0x47, 0x08,                               // mov qword ptr [rdi + 8], r8
        0xC7, 0x07, 0xDD, 0xCC, 0xBB, 0xAA,                   // mov dword ptr [rdi], 0xAABBCCDD
        // Reads: widths 1, 2, 4, 8 (seed upper bits to verify x86-64 extension behavior)
        0x48, 0xB8, 0x00, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11, // mov rax, 0x1122334455667700
        0x8A, 0x07,                                           // mov al, byte ptr [rdi]
        0x48, 0xBA, 0x00, 0x00, 0xFE, 0xCA, 0xEF, 0xBE, 0xAD, 0xDE, // mov rdx, 0xDEADBEEFCAFE0000
        0x66, 0x8B, 0x57, 0x02,                               // mov dx, word ptr [rdi + 2]
        0x48, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // mov rbx, 0xFFFFFFFFFFFFFFFF
        0x8B, 0x5F, 0x04,                                     // mov ebx, dword ptr [rdi + 4]
        0x4C, 0x8B, 0x4F, 0x08,                               // mov r9, qword ptr [rdi + 8]
        // Store observed register values into guest RAM at 0x5800
        0xBD, 0x00, 0x58, 0x00, 0x00,                         // mov ebp, 0x5800
        0x48, 0x89, 0x45, 0x00,                               // mov qword ptr [rbp + 0], rax
        0x48, 0x89, 0x55, 0x08,                               // mov qword ptr [rbp + 8], rdx
        0x48, 0x89, 0x5D, 0x10,                               // mov qword ptr [rbp + 16], rbx
        0x4C, 0x89, 0x4D, 0x18,                               // mov qword ptr [rbp + 24], r9
        // Emit "MMIO64\n" via COM1 and HLT
        0xBA, 0xF8, 0x03, 0x00, 0x00,                         // mov edx, 0x03F8
        0xB0, b'M', 0xEE,
        0xB0, b'M', 0xEE,
        0xB0, b'I', 0xEE,
        0xB0, b'O', 0xEE,
        0xB0, b'6', 0xEE,
        0xB0, b'4', 0xEE,
        0xB0, b'\n', 0xEE,
        0xF4,                                                 // hlt
    ];
    mem.write_at(STUB_ADDR as usize, stub)
        .expect("write 64-bit MMIO width test stub");

    vm.map_memory(0, 0x0000, mem.clone(), MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let sregs = configure_long_mode_sregs(vcpu.get_sregs().expect("sregs"), PML4_ADDR, GDT_ADDR);
    vcpu.set_sregs(&sregs).expect("set 64-bit sregs");
    vcpu.set_regs(&StandardRegs {
        rip: STUB_ADDR,
        rsp: STACK_TOP,
        rflags: 0x0002,
        ..StandardRegs::default()
    })
    .expect("set 64-bit regs");

    let mmio_win = SharedTestMmioWindow(Arc::new(Mutex::new(TestMmioWindow::default())));
    let mut mmio_bus = MmioBus::new();
    mmio_bus
        .register(
            MmioRange::new(MMIO_BASE, 0x1000).expect("mmio range"),
            Box::new(mmio_win.clone()),
        )
        .expect("register MMIO window");

    let mut pio_bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut pio_bus);

    let mut halted = false;
    for _ in 0..DEFAULT_MAX_EXITS {
        match vcpu.run().expect("run mmio width guest") {
            VmExit::Mmio {
                is_write: true,
                addr,
                size,
                value,
            } => {
                mmio_bus.write(addr, size, value);
            }
            VmExit::Mmio {
                is_write: false,
                addr,
                size,
                ..
            } => {
                let value = mmio_bus.read(addr, size);
                vcpu.complete_mmio_read(value).expect("complete MMIO read");
            }
            VmExit::Pio {
                direction: IoDirection::Out,
                port,
                size,
                value,
            } => {
                pio_bus.write(port, size, value);
            }
            VmExit::Hlt => {
                halted = true;
                break;
            }
            other => panic!("unexpected VmExit in assert_mmio_read_write_widths: {other:?}"),
        }
    }
    assert!(halted, "MMIO width guest must stop at HLT");

    {
        let guard = mmio_win.0.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(
            guard.writes,
            vec![
                (0, 1, 0x11),
                (2, 2, 0x2233),
                (4, 4, 0x4455_6677),
                (8, 8, 0x8899_AABB_CCDD_EEFF),
                (0, 4, 0xAABB_CCDD),
            ]
        );
        assert_eq!(guard.reads, vec![(0, 1), (2, 2), (4, 4), (8, 8)]);
    }

    let mut observed = [0_u8; 32];
    mem.read_at(SCRATCH_ADDR as usize, &mut observed)
        .expect("read guest observed MMIO values");
    let rax_obs = u64::from_le_bytes(observed[0..8].try_into().unwrap());
    let rdx_obs = u64::from_le_bytes(observed[8..16].try_into().unwrap());
    let rbx_obs = u64::from_le_bytes(observed[16..24].try_into().unwrap());
    let r9_obs = u64::from_le_bytes(observed[24..32].try_into().unwrap());

    assert_eq!(rax_obs, 0x1122_3344_5566_77DD);
    assert_eq!(rdx_obs, 0xDEAD_BEEF_CAFE_AABB);
    assert_eq!(rbx_obs, 0x0000_0000_4455_6677);
    assert_eq!(r9_obs, 0x8899_AABB_CCDD_EEFF);

    let serial = sink.snapshot();
    assert_eq!(serial, b"MMIO64\n");
    serial
}

/// Shared conformance test: UART THRE IRQ4 via [`Ioapic`] wakes a 64-bit guest in `HLT`
/// and runs its IDT handler, printing `"IRQ\n"` to COM1 on both KVM and WHP.
pub fn assert_uart_thre_irq_wakes_hlt_and_prints_irq<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const PML4_ADDR: u64 = 0x1000;
    const GDT_ADDR: u64 = 0x4000;
    const CODE_ADDR: u64 = 0x4100;
    const ISR_ADDR: u64 = 0x4300;
    const STACK_TOP: u64 = 0x6000;
    const IDT_ADDR: u64 = 0x7000;
    const PD_MMIO_ADDR: u64 = 0x8000;

    const IRQ4_VECTOR: u8 = 0x24;

    let mut vm = hv
        .create_vm_with_config(VmConfig::with_lapic())
        .expect("create_vm_with_config(with_lapic) should succeed");
    let mem = HostMemory::new_zeroed(9 * 4096).expect("allocate 36 KiB guest RAM");
    setup_long_mode_page_tables_and_gdt(&mem, Some(PD_MMIO_ADDR));
    write_idt_gate_64(&mem, IDT_ADDR, IRQ4_VECTOR, 0x08, ISR_ADDR);

    #[rustfmt::skip]
    let guest_main: &[u8] = &[
        0xB8, 0xF0, 0x00, 0xE0, 0xFE,       // mov eax, 0xFEE0_00F0 (LAPIC SVR)
        0xC7, 0x00, 0xFF, 0x01, 0x00, 0x00, // mov dword ptr [rax], 0x1FF
        0xB8, 0x00, 0x00, 0xC0, 0xFE,       // mov eax, 0xFEC0_0000 (IOAPIC IOREGSEL)
        0xB9, 0x10, 0x00, 0xC0, 0xFE,       // mov ecx, 0xFEC0_0010 (IOAPIC IOWIN)
        0xC7, 0x00, 0x18, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0x18 (REDTBL[4] lo)
        0xC7, 0x01, IRQ4_VECTOR, 0x00, 0x00, 0x00, // mov dword ptr [rcx], 0x24 (edge, unmasked, Fixed)
        0xC7, 0x00, 0x19, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0x19 (REDTBL[4] hi)
        0xC7, 0x01, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rcx], 0x00 (dest APIC ID 0)
        0xBA, 0xF9, 0x03, 0x00, 0x00,       // mov edx, 0x03F9 (COM1 IER)
        0xB0, 0x02,                         // mov al, 0x02 (IER_ETBEI / THRE enable)
        0xEE,                               // out dx, al
        0xFB,                               // sti
        // wait_loop:
        0xF4,                               // hlt
        0xB8, 0x00, 0x61, 0x00, 0x00,       // mov eax, 0x6100 (FLAG_ADDR)
        0x80, 0x38, 0x01,                   // cmp byte ptr [rax], 1
        0x75, 0xF5,                         // jne wait_loop (-11)
        0xBA, 0x10, 0x05, 0x00, 0x00,       // mov edx, 0x0510 (test exit port)
        0x31, 0xC0,                         // xor eax, eax
        0xEE,                               // out dx, al
    ];

    #[rustfmt::skip]
    let guest_isr: &[u8] = &[
        0x50,                               // push rax
        0x52,                               // push rdx
        0xBA, 0xF8, 0x03, 0x00, 0x00,       // mov edx, 0x03F8 (COM1 THR)
        0xB0, b'I', 0xEE,
        0xB0, b'R', 0xEE,
        0xB0, b'Q', 0xEE,
        0xB0, b'\n', 0xEE,
        0xB8, 0x00, 0x61, 0x00, 0x00,       // mov eax, 0x6100 (FLAG_ADDR)
        0xC6, 0x00, 0x01,                   // mov byte ptr [rax], 1
        0xB8, 0xB0, 0x00, 0xE0, 0xFE,       // mov eax, 0xFEE0_00B0 (LAPIC EOI)
        0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0
        0x5A,                               // pop rdx
        0x58,                               // pop rax
        0x48, 0xCF,                         // iretq
    ];

    mem.write_at(CODE_ADDR as usize, guest_main)
        .expect("write IRQ guest main");
    mem.write_at(ISR_ADDR as usize, guest_isr)
        .expect("write IRQ guest ISR");

    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let mut sregs =
        configure_long_mode_sregs(vcpu.get_sregs().expect("sregs"), PML4_ADDR, GDT_ADDR);
    sregs.idt = DescriptorTable {
        base: IDT_ADDR,
        limit: 0x0FFF,
    };
    vcpu.set_sregs(&sregs).expect("set 64-bit sregs with IDT");
    vcpu.set_regs(&StandardRegs {
        rip: CODE_ADDR,
        rsp: STACK_TOP,
        rflags: 0x0002,
        ..StandardRegs::default()
    })
    .expect("set initial 64-bit regs");

    let mut pio_bus = PortIoBus::new();
    let (uart, sink) = attach_shared_com1_uart(&mut pio_bus);

    let ioapic = Arc::new(Mutex::new(Ioapic::new()));
    let mut mmio_bus = MmioBus::new();
    mmio_bus
        .register(
            MmioRange::new(IOAPIC_DEFAULT_BASE, IOAPIC_MMIO_LEN).expect("IOAPIC range"),
            Box::new(Arc::clone(&ioapic)),
        )
        .expect("register IOAPIC on MmioBus");

    let mut prev_uart_irq = false;
    let mut clean_exit = false;

    for _ in 0..DEFAULT_MAX_EXITS {
        match vcpu.run().expect("run UART THRE IRQ guest") {
            VmExit::Mmio {
                is_write: true,
                addr,
                size,
                value,
            } => {
                mmio_bus.write(addr, size, value);
            }
            VmExit::Mmio {
                is_write: false,
                addr,
                size,
                ..
            } => {
                let value = mmio_bus.read(addr, size);
                vcpu.complete_mmio_read(value)
                    .expect("complete IOAPIC MMIO read");
            }
            VmExit::Pio {
                direction: IoDirection::Out,
                port,
                size,
                value,
            } => {
                if port == TEST_EXIT_PORT {
                    clean_exit = true;
                    break;
                }
                pio_bus.write(port, size, value);
                let cur_uart_irq = uart.lock().unwrap_or_else(|e| e.into_inner()).irq_pending();
                if !prev_uart_irq && cur_uart_irq {
                    if let Some(irq_msg) = ioapic
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .trigger_edge(4)
                    {
                        vm.inject_interrupt(interrupt_message_from_ioapic(irq_msg))
                            .expect("inject UART IRQ4 through IOAPIC");
                    }
                }
                prev_uart_irq = cur_uart_irq;
            }
            VmExit::Pio {
                direction: IoDirection::In,
                port,
                size,
                ..
            } => {
                let value = pio_bus.read(port, size);
                let mut regs = vcpu.get_regs().expect("get_regs");
                regs.rax = inject_pio_in_rax(regs.rax, size, value).expect("inject PIO IN");
                vcpu.set_regs(&regs).expect("set_regs");
            }
            VmExit::IoapicEoi { vector } => {
                ioapic.lock().unwrap_or_else(|e| e.into_inner()).eoi(vector);
            }
            VmExit::Hlt => {
                std::thread::sleep(Duration::from_millis(1));
            }
            other => panic!(
                "unexpected VmExit in assert_uart_thre_irq_wakes_hlt_and_prints_irq: {other:?}"
            ),
        }
    }

    assert!(
        clean_exit,
        "UART THRE IRQ4 guest must wake from HLT, run ISR, and exit cleanly"
    );
    let output = sink.snapshot();
    assert_eq!(output, b"IRQ\n");
    output
}

/// Shared conformance test: in-hypervisor LAPIC one-shot timer wakes a 64-bit guest in `HLT`
/// and runs its IDT vector `0x20` handler, printing `"TICK\n"` to COM1 on both KVM and WHP.
pub fn assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const PML4_ADDR: u64 = 0x1000;
    const GDT_ADDR: u64 = 0x4000;
    const CODE_ADDR: u64 = 0x4100;
    const ISR_ADDR: u64 = 0x4300;
    const STACK_TOP: u64 = 0x6000;
    const IDT_ADDR: u64 = 0x7000;
    const PD_MMIO_ADDR: u64 = 0x8000;

    const TIMER_VECTOR: u8 = 0x20;

    let mut vm = hv
        .create_vm_with_config(VmConfig::with_lapic())
        .expect("create_vm_with_config(with_lapic) should succeed");
    let mem = HostMemory::new_zeroed(9 * 4096).expect("allocate 36 KiB guest RAM");
    setup_long_mode_page_tables_and_gdt(&mem, Some(PD_MMIO_ADDR));
    write_idt_gate_64(&mem, IDT_ADDR, TIMER_VECTOR, 0x08, ISR_ADDR);

    #[rustfmt::skip]
    let guest_main: &[u8] = &[
        0xB8, 0xF0, 0x00, 0xE0, 0xFE,       // mov eax, 0xFEE0_00F0 (LAPIC SVR)
        0xC7, 0x00, 0xFF, 0x01, 0x00, 0x00, // mov dword ptr [rax], 0x1FF
        0xB8, 0xE0, 0x03, 0xE0, 0xFE,       // mov eax, 0xFEE0_03E0 (LAPIC DCR)
        0xC7, 0x00, 0x0B, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0x0B (divide by 1)
        0xB8, 0x20, 0x03, 0xE0, 0xFE,       // mov eax, 0xFEE0_0320 (LAPIC LVT Timer)
        0xC7, 0x00, TIMER_VECTOR, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0x20 (one-shot, unmasked)
        0xB8, 0x80, 0x03, 0xE0, 0xFE,       // mov eax, 0xFEE0_0380 (LAPIC TICR)
        0xC7, 0x00, 0x40, 0x42, 0x0F, 0x00, // mov dword ptr [rax], 1_000_000 (0x000F_4240)
        0xFB,                               // sti
        // wait_loop:
        0xF4,                               // hlt
        0xB8, 0x00, 0x61, 0x00, 0x00,       // mov eax, 0x6100 (FLAG_ADDR)
        0x80, 0x38, 0x01,                   // cmp byte ptr [rax], 1
        0x75, 0xF5,                         // jne wait_loop (-11)
        0xBA, 0x10, 0x05, 0x00, 0x00,       // mov edx, 0x0510
        0x31, 0xC0,                         // xor eax, eax
        0xEE,                               // out dx, al
    ];

    #[rustfmt::skip]
    let guest_isr: &[u8] = &[
        0x50,                               // push rax
        0x52,                               // push rdx
        0xBA, 0xF8, 0x03, 0x00, 0x00,       // mov edx, 0x03F8 (COM1 THR)
        0xB0, b'T', 0xEE,
        0xB0, b'I', 0xEE,
        0xB0, b'C', 0xEE,
        0xB0, b'K', 0xEE,
        0xB0, b'\n', 0xEE,
        0xB8, 0x00, 0x61, 0x00, 0x00,       // mov eax, 0x6100 (FLAG_ADDR)
        0xC6, 0x00, 0x01,                   // mov byte ptr [rax], 1
        0xB8, 0xB0, 0x00, 0xE0, 0xFE,       // mov eax, 0xFEE0_00B0 (LAPIC EOI)
        0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0
        0x5A,                               // pop rdx
        0x58,                               // pop rax
        0x48, 0xCF,                         // iretq
    ];

    mem.write_at(CODE_ADDR as usize, guest_main)
        .expect("write LAPIC timer guest main");
    mem.write_at(ISR_ADDR as usize, guest_isr)
        .expect("write LAPIC timer guest ISR");

    vm.map_memory(0, 0x0000, mem, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let mut sregs =
        configure_long_mode_sregs(vcpu.get_sregs().expect("sregs"), PML4_ADDR, GDT_ADDR);
    sregs.idt = DescriptorTable {
        base: IDT_ADDR,
        limit: 0x0FFF,
    };
    vcpu.set_sregs(&sregs).expect("set 64-bit sregs with IDT");
    vcpu.set_regs(&StandardRegs {
        rip: CODE_ADDR,
        rsp: STACK_TOP,
        rflags: 0x0002,
        ..StandardRegs::default()
    })
    .expect("set initial 64-bit regs");

    let mut pio_bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut pio_bus);
    let mut clean_exit = false;

    for _ in 0..DEFAULT_MAX_EXITS {
        match vcpu.run().expect("run LAPIC one-shot timer guest") {
            VmExit::Pio {
                direction: IoDirection::Out,
                port,
                size,
                value,
            } => {
                if port == TEST_EXIT_PORT {
                    clean_exit = true;
                    break;
                }
                pio_bus.write(port, size, value);
            }
            VmExit::IoapicEoi { .. } => {}
            VmExit::Hlt => {
                std::thread::sleep(Duration::from_millis(1));
            }
            other => {
                panic!("unexpected VmExit in assert_lapic_oneshot_timer_wakes_hlt_and_prints_tick: {other:?}")
            }
        }
    }

    assert!(
        clean_exit,
        "LAPIC one-shot timer guest must wake from HLT, run ISR, and exit cleanly"
    );
    let output = sink.snapshot();
    assert_eq!(output, b"TICK\n");
    output
}

/// Shared conformance test: asynchronous `"pit-irq0"` thread drives PIT Channel 0 through
/// [`Ioapic`] pin 2 -> vector `0x30` via [`crate::InterruptInjector`] while the 64-bit guest spins
/// purely in RAM (zero `HLT`, zero port I/O exits during the wait), delivering >= 5 ticks within
/// 500 ms and printing `"PIT\n"` to COM1 on both KVM and WHP.
pub fn assert_pit_irq0_ticks_without_exits<H: Hypervisor>(hv: &H) -> Vec<u8> {
    const PML4_ADDR: u64 = 0x1000;
    const GDT_ADDR: u64 = 0x4000;
    const CODE_ADDR: u64 = 0x4100;
    const ISR_ADDR: u64 = 0x4300;
    const STACK_TOP: u64 = 0x6000;
    const TICK_COUNT_ADDR: u64 = 0x6100;
    const IDT_ADDR: u64 = 0x7000;
    const PD_MMIO_ADDR: u64 = 0x8000;

    const PIT_VECTOR: u8 = 0x30;

    let mut vm = hv
        .create_vm_with_config(VmConfig::with_lapic())
        .expect("create_vm_with_config(with_lapic) should succeed");
    let mem = HostMemory::new_zeroed(9 * 4096).expect("allocate 36 KiB guest RAM");
    setup_long_mode_page_tables_and_gdt(&mem, Some(PD_MMIO_ADDR));
    write_idt_gate_64(&mem, IDT_ADDR, PIT_VECTOR, 0x08, ISR_ADDR);

    #[rustfmt::skip]
    let guest_main: &[u8] = &[
        0xB8, 0xF0, 0x00, 0xE0, 0xFE,       // mov eax, 0xFEE0_00F0 (LAPIC SVR)
        0xC7, 0x00, 0xFF, 0x01, 0x00, 0x00, // mov dword ptr [rax], 0x1FF
        0xB8, 0x00, 0x00, 0xC0, 0xFE,       // mov eax, 0xFEC0_0000 (IOAPIC IOREGSEL)
        0xB9, 0x10, 0x00, 0xC0, 0xFE,       // mov ecx, 0xFEC0_0010 (IOAPIC IOWIN)
        0xC7, 0x00, 0x14, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0x14 (REDTBL[2] lo)
        0xC7, 0x01, PIT_VECTOR, 0x00, 0x00, 0x00, // mov dword ptr [rcx], 0x30 (edge, unmasked, Fixed)
        0xC7, 0x00, 0x15, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0x15 (REDTBL[2] hi)
        0xC7, 0x01, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rcx], 0x00 (dest APIC ID 0)
        0xBA, 0x43, 0x00, 0x00, 0x00,       // mov edx, 0x0043 (PIT control)
        0xB0, 0x34,                         // mov al, 0x34 (Ch0, Lo+Hi, Mode 2, Binary)
        0xEE,                               // out dx, al
        0xBA, 0x40, 0x00, 0x00, 0x00,       // mov edx, 0x0040 (PIT Ch0 data)
        0xB0, 0x9C,                         // mov al, 0x9C (11932 & 0xFF -> ~100 Hz)
        0xEE,                               // out dx, al
        0xB0, 0x2E,                         // mov al, 0x2E (11932 >> 8)
        0xEE,                               // out dx, al
        0xFB,                               // sti
        0xB8, 0x00, 0x61, 0x00, 0x00,       // mov eax, 0x6100 (TICK_COUNT_ADDR)
        // spin_loop (pure RAM, no HLT, no port I/O):
        0x8B, 0x08,                         // mov ecx, dword ptr [rax]
        0x83, 0xF9, 0x05,                   // cmp ecx, 5
        0x72, 0xF9,                         // jb spin_loop (-7)
        0xBA, 0xF8, 0x03, 0x00, 0x00,       // mov edx, 0x03F8 (COM1 THR)
        0xB0, b'P', 0xEE,
        0xB0, b'I', 0xEE,
        0xB0, b'T', 0xEE,
        0xB0, b'\n', 0xEE,
        0xBA, 0x10, 0x05, 0x00, 0x00,       // mov edx, 0x0510 (test exit port)
        0x31, 0xC0,                         // xor eax, eax
        0xEE,                               // out dx, al
    ];

    #[rustfmt::skip]
    let guest_isr: &[u8] = &[
        0x50,                               // push rax
        0xB8, 0x00, 0x61, 0x00, 0x00,       // mov eax, 0x6100 (TICK_COUNT_ADDR)
        0xFF, 0x00,                         // inc dword ptr [rax]
        0xB8, 0xB0, 0x00, 0xE0, 0xFE,       // mov eax, 0xFEE0_00B0 (LAPIC EOI)
        0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, // mov dword ptr [rax], 0
        0x58,                               // pop rax
        0x48, 0xCF,                         // iretq
    ];

    mem.write_at(CODE_ADDR as usize, guest_main)
        .expect("write PIT async guest main");
    mem.write_at(ISR_ADDR as usize, guest_isr)
        .expect("write PIT async guest ISR");

    vm.map_memory(0, 0x0000, mem.clone(), MemoryPermissions::READ_WRITE_EXEC)
        .expect("map guest RAM");

    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let mut sregs =
        configure_long_mode_sregs(vcpu.get_sregs().expect("sregs"), PML4_ADDR, GDT_ADDR);
    sregs.idt = DescriptorTable {
        base: IDT_ADDR,
        limit: 0x0FFF,
    };
    vcpu.set_sregs(&sregs).expect("set 64-bit sregs with IDT");
    vcpu.set_regs(&StandardRegs {
        rip: CODE_ADDR,
        rsp: STACK_TOP,
        rflags: 0x0002,
        ..StandardRegs::default()
    })
    .expect("set initial 64-bit regs");

    let mut pio_bus = PortIoBus::new();
    let sink = attach_com1_uart(&mut pio_bus);

    let pit = Arc::new(Mutex::new(Pit8254::new()));
    pio_bus
        .register(
            PortRange::new(PIT_BASE_PORT, PIT_PORT_LEN).expect("PIT port range"),
            Box::new(Arc::clone(&pit)),
        )
        .expect("register PIT on PortIoBus");

    let ioapic = Arc::new(Mutex::new(Ioapic::new()));
    let mut mmio_bus = MmioBus::new();
    mmio_bus
        .register(
            MmioRange::new(IOAPIC_DEFAULT_BASE, IOAPIC_MMIO_LEN).expect("IOAPIC range"),
            Box::new(Arc::clone(&ioapic)),
        )
        .expect("register IOAPIC on MmioBus");

    let injected_interrupts = Arc::new(AtomicU64::new(0));
    let mut pit_timer = PitIrq0Thread::spawn(
        Arc::clone(&pit),
        Arc::clone(&ioapic),
        vm.interrupt_injector(),
        PIT_IRQ0_GSI_PIN,
        Arc::clone(&injected_interrupts),
    )
    .expect("spawn pit-irq0 background thread");

    let started = Instant::now();
    let mut clean_exit = false;

    for _ in 0..DEFAULT_MAX_EXITS {
        match vcpu.run().expect("run PIT IRQ0 spin guest") {
            VmExit::Mmio {
                is_write: true,
                addr,
                size,
                value,
            } => {
                mmio_bus.write(addr, size, value);
            }
            VmExit::Mmio {
                is_write: false,
                addr,
                size,
                ..
            } => {
                let value = mmio_bus.read(addr, size);
                vcpu.complete_mmio_read(value)
                    .expect("complete IOAPIC MMIO read");
            }
            VmExit::Pio {
                direction: IoDirection::Out,
                port,
                size,
                value,
            } => {
                if port == TEST_EXIT_PORT {
                    clean_exit = true;
                    break;
                }
                pio_bus.write(port, size, value);
            }
            VmExit::Pio {
                direction: IoDirection::In,
                port,
                size,
                ..
            } => {
                let value = pio_bus.read(port, size);
                let mut regs = vcpu.get_regs().expect("get_regs");
                regs.rax = inject_pio_in_rax(regs.rax, size, value).expect("inject PIO IN");
                vcpu.set_regs(&regs).expect("set_regs");
            }
            VmExit::IoapicEoi { vector } => {
                ioapic.lock().unwrap_or_else(|e| e.into_inner()).eoi(vector);
            }
            VmExit::Hlt => {
                panic!("PIT IRQ0 no-exit spin guest must never execute HLT");
            }
            other => {
                panic!("unexpected VmExit in assert_pit_irq0_ticks_without_exits: {other:?}")
            }
        }
    }

    let elapsed = started.elapsed();
    let pulses = pit_timer.pulses_delivered();
    let injected = pit_timer.injected_interrupts();
    pit_timer.stop();

    assert!(
        clean_exit,
        "PIT IRQ0 guest must receive >= 5 interrupts while spinning in RAM and exit cleanly"
    );
    assert!(
        elapsed <= Duration::from_millis(500),
        "PIT IRQ0 guest took {elapsed:?} for 5 ticks at ~100 Hz (expected <= 500 ms; pulses={pulses}, injected={injected})"
    );

    let mut count_bytes = [0_u8; 4];
    mem.read_at(TICK_COUNT_ADDR as usize, &mut count_bytes)
        .expect("read guest PIT IRQ0 tick count");
    let guest_ticks = u32::from_le_bytes(count_bytes);
    assert!(
        guest_ticks >= 5,
        "expected guest PIT IRQ0 ISR count >= 5, got {guest_ticks} (pulses={pulses}, injected={injected})"
    );

    let output = sink.snapshot();
    assert_eq!(output, b"PIT\n");
    output
}

/// Applies the 64-bit long-mode control registers, GDT, and segment selectors used by the test.
pub fn configure_long_mode_sregs(
    mut sregs: SpecialRegs,
    pml4_addr: u64,
    gdt_addr: u64,
) -> SpecialRegs {
    const CR0_PE: u64 = 1 << 0;
    const CR0_PG: u64 = 1 << 31;
    const CR4_PAE: u64 = 1 << 5;
    const EFER_LME: u64 = 1 << 8;
    const EFER_LMA: u64 = 1 << 10;

    sregs.cr3 = pml4_addr;
    sregs.cr4 |= CR4_PAE;
    sregs.efer |= EFER_LME | EFER_LMA;
    sregs.cr0 |= CR0_PE | CR0_PG;
    sregs.gdt = DescriptorTable {
        base: gdt_addr,
        limit: 23,
    };

    sregs.cs.base = 0;
    sregs.cs.limit = 0xFFFF_FFFF;
    sregs.cs.selector = 0x08;
    sregs.cs.type_ = 0x0B;
    sregs.cs.present = true;
    sregs.cs.dpl = 0;
    sregs.cs.db = false;
    sregs.cs.s = true;
    sregs.cs.l = true;
    sregs.cs.g = true;
    sregs.cs.avl = false;

    for data_seg in [
        &mut sregs.ds,
        &mut sregs.es,
        &mut sregs.fs,
        &mut sregs.gs,
        &mut sregs.ss,
    ] {
        data_seg.base = 0;
        data_seg.limit = 0xFFFF_FFFF;
        data_seg.selector = 0x10;
        data_seg.type_ = 0x03;
        data_seg.present = true;
        data_seg.dpl = 0;
        data_seg.db = true;
        data_seg.s = true;
        data_seg.l = false;
        data_seg.g = true;
        data_seg.avl = false;
    }

    sregs.tr.base = 0;
    sregs.tr.limit = 0xFFFF;
    sregs.tr.selector = 0;
    sregs.tr.type_ = 0x0B;
    sregs.tr.present = true;
    sregs.tr.dpl = 0;
    sregs.tr.db = false;
    sregs.tr.s = false;
    sregs.tr.l = false;
    sregs.tr.g = false;
    sregs.tr.avl = false;

    sregs
}

const MAX_RECENT_EXITS: usize = 16;

fn format_serial_tail(bytes: &[u8], max_bytes: usize) -> String {
    let start = bytes.len().saturating_sub(max_bytes);
    String::from_utf8_lossy(&bytes[start..]).into_owned()
}

fn contains_romi_init_ok(bytes: &[u8]) -> bool {
    bytes
        .windows(b"ROMI INIT OK".len())
        .any(|w| w == b"ROMI INIT OK")
}

fn record_recent_exit(ring: &mut VecDeque<VmExit>, exit: VmExit) {
    if ring.len() == MAX_RECENT_EXITS {
        ring.pop_front();
    }
    ring.push_back(exit);
}

fn format_vm_exit_entry(exit: VmExit) -> String {
    match exit {
        VmExit::Pio {
            direction,
            port,
            size,
            value,
        } => match direction {
            IoDirection::In => format!("PioIn port=0x{port:04x} size={size} value=0x{value:08x}"),
            IoDirection::Out => {
                format!("PioOut port=0x{port:04x} size={size} value=0x{value:08x}")
            }
        },
        VmExit::Mmio {
            is_write,
            addr,
            size,
            value,
        } => {
            let op = if is_write { "MmioWrite" } else { "MmioRead" };
            format!("{op} addr=0x{addr:016x} size={size} value=0x{value:016x}")
        }
        VmExit::Hlt => "Hlt".to_owned(),
        VmExit::Shutdown => "Shutdown".to_owned(),
        VmExit::IoapicEoi { vector } => format!("IoapicEoi vector=0x{vector:02x}"),
        VmExit::Unhandled { reason, detail } => {
            format!("Unhandled reason=0x{reason:x} ({reason}) detail={detail}")
        }
    }
}

fn format_recent_exits(ring: &VecDeque<VmExit>) -> String {
    if ring.is_empty() {
        return "  <none>".to_owned();
    }
    let mut out = String::new();
    for (idx, &exit) in ring.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let _ = write!(out, "  [{idx:02}] {}", format_vm_exit_entry(exit));
    }
    out
}

struct BootTimerDiagnostics<'a> {
    ioapic: &'a Arc<Mutex<Ioapic>>,
    pit: &'a Arc<Mutex<Pit8254>>,
    irq0_pulses_delivered: u64,
    injected_interrupts: u64,
}

fn format_boot_failure_diagnostics<V: Vcpu>(
    vcpu: &V,
    serial_bytes: &[u8],
    recent_exits: &VecDeque<VmExit>,
    halted: bool,
    timer: &BootTimerDiagnostics<'_>,
) -> String {
    let regs_line = match (vcpu.get_regs(), vcpu.get_sregs()) {
        (Ok(regs), Ok(sregs)) => format!(
            "RIP=0x{:016x} RSP=0x{:016x} CR0=0x{:016x} CR3=0x{:016x} CR4=0x{:016x} EFER=0x{:016x} halted={halted}",
            regs.rip, regs.rsp, sregs.cr0, sregs.cr3, sregs.cr4, sregs.efer
        ),
        (Ok(regs), Err(err)) => format!(
            "RIP=0x{:016x} RSP=0x{:016x} <get_sregs failed: {err}> halted={halted}",
            regs.rip, regs.rsp
        ),
        (Err(err), Ok(sregs)) => format!(
            "<get_regs failed: {err}> CR0=0x{:016x} CR3=0x{:016x} CR4=0x{:016x} EFER=0x{:016x} halted={halted}",
            sregs.cr0, sregs.cr3, sregs.cr4, sregs.efer
        ),
        (Err(r_err), Err(s_err)) => {
            format!("<get_regs failed: {r_err}; get_sregs failed: {s_err}> halted={halted}")
        }
    };

    let pin2_entry = timer
        .ioapic
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .redirection_entry(usize::from(PIT_IRQ0_GSI_PIN));
    let (ch0_mode, ch0_reload) = {
        let pit_guard = timer.pit.lock().unwrap_or_else(|e| e.into_inner());
        (pit_guard.channel_mode(0), pit_guard.channel_reload(0))
    };
    let timer_line = format!(
        "ioapic_pin2_redir={} pit_ch0_mode={:?} pit_ch0_reload={:?} irq0_pulses_delivered={} injected_interrupt_count={}",
        pin2_entry.map_or_else(|| "<none>".to_owned(), |v| format!("0x{v:016x}")),
        ch0_mode,
        ch0_reload,
        timer.irq0_pulses_delivered,
        timer.injected_interrupts,
    );

    format!(
        "--- vCPU state ---\n{regs_line}\n--- Timer & IRQ state ---\n{timer_line}\n--- Last {} VM exits ---\n{}\n--- Serial tail (last 8 KiB) ---\n{}",
        recent_exits.len(),
        format_recent_exits(recent_exits),
        format_serial_tail(serial_bytes, 8192),
    )
}

fn maybe_pulse_uart_irq4<V: VirtualMachine>(
    vm: &mut V,
    uart: &Arc<Mutex<Uart16550>>,
    ioapic: &Arc<Mutex<Ioapic>>,
    prev_uart_irq: &mut bool,
    injected_interrupts: &AtomicU64,
) {
    let cur_uart_irq = uart.lock().unwrap_or_else(|e| e.into_inner()).irq_pending();
    if !*prev_uart_irq && cur_uart_irq {
        let msg_opt = ioapic
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .trigger_edge(4);
        if let Some(msg) = msg_opt {
            let hv_msg = interrupt_message_from_ioapic(msg);
            if vm.inject_interrupt(hv_msg).is_ok() {
                injected_interrupts.fetch_add(1, Ordering::SeqCst);
            }
        }
    }
    *prev_uart_irq = cur_uart_irq;
}

/// Shared `M1-04` conformance runner: boots an unmodified Linux `x86-64` `bzImage` + `initramfs`
/// to `/init` (`"ROMI INIT OK\n"`) and clean reboot (`VmExit::Shutdown` or `8042`/`0x92` reset)
/// using [`PortIoBus`], [`MmioBus`], [`Ioapic`], [`Pic8259`], [`Pit8254`], [`CmosRtc`],
/// [`Kbd8042`], [`SystemControlPortB`], and [`Uart16550`].
pub fn boot_linux_to_init<H: Hypervisor>(
    hv: &H,
    kernel_path: &Path,
    initrd_path: &Path,
) -> Vec<u8> {
    const LINUX_BOOT_TIMEOUT: Duration = Duration::from_secs(120);

    let kernel = std::fs::read(kernel_path).unwrap_or_else(|err| {
        panic!(
            "failed to read guest kernel bzImage at {}: {err}",
            kernel_path.display()
        )
    });
    let initrd = std::fs::read(initrd_path).unwrap_or_else(|err| {
        panic!(
            "failed to read guest initramfs at {}: {err}",
            initrd_path.display()
        )
    });

    let mut vm = hv
        .create_vm_with_config(VmConfig::with_lapic())
        .expect("create_vm_with_config(with_lapic) should succeed");
    let mut vcpu = vm.create_vcpu(0).expect("create vcpu 0");
    let base_sregs = vcpu.get_sregs().expect("get initial vcpu sregs");

    let prep = prepare_linux_boot(&kernel, &initrd, PINNED_CMDLINE, base_sregs)
        .expect("prepare unmodified Linux bzImage boot layout");
    vm.map_memory(0, 0x0000, prep.memory, MemoryPermissions::READ_WRITE_EXEC)
        .expect("map Linux guest RAM at GPA 0");
    vcpu.set_sregs(&prep.initial_sregs)
        .expect("set 64-bit Linux boot SpecialRegs");
    vcpu.set_regs(&prep.initial_regs)
        .expect("set 64-bit Linux boot StandardRegs");

    let mut pio_bus = PortIoBus::new();
    let (uart, sink) = attach_shared_com1_uart(&mut pio_bus);

    let pit = Arc::new(Mutex::new(Pit8254::new()));
    pio_bus
        .register(
            PortRange::new(PIT_BASE_PORT, PIT_PORT_LEN).expect("PIT port range"),
            Box::new(Arc::clone(&pit)),
        )
        .expect("register PIT");

    let pic = Arc::new(Mutex::new(Pic8259::new()));
    register_pic8259(&mut pio_bus, pic).expect("register master/slave 8259A PIC");

    pio_bus
        .register(
            PortRange::new(CMOS_BASE_PORT, CMOS_PORT_LEN).expect("CMOS port range"),
            Box::new(CmosRtc::new()),
        )
        .expect("register CMOS/RTC");

    let kbd = Arc::new(Mutex::new(Kbd8042::new()));
    register_kbd8042(&mut pio_bus, Arc::clone(&kbd)).expect("register 8042 controller");

    pio_bus
        .register(
            PortRange::new(SYSTEM_CONTROL_B_PORT, 1).expect("port 0x61 range"),
            Box::new(SystemControlPortB::new(Arc::clone(&pit))),
        )
        .expect("register System Control Port B (0x61)");

    let port92 = Arc::new(Mutex::new(FastA20ResetPort92::new()));
    pio_bus
        .register(
            PortRange::new(PORT92_FAST_RESET_PORT, 1).expect("port 0x92 range"),
            Box::new(Arc::clone(&port92)),
        )
        .expect("register Fast A20/Reset port 0x92");

    let ioapic = Arc::new(Mutex::new(Ioapic::new()));
    let mut mmio_bus = MmioBus::new();
    mmio_bus
        .register(
            MmioRange::new(IOAPIC_DEFAULT_BASE, IOAPIC_MMIO_LEN).expect("IOAPIC MMIO range"),
            Box::new(Arc::clone(&ioapic)),
        )
        .expect("register IOAPIC");

    let injected_interrupts = Arc::new(AtomicU64::new(0));
    let mut pit_timer = PitIrq0Thread::spawn(
        Arc::clone(&pit),
        Arc::clone(&ioapic),
        vm.interrupt_injector(),
        PIT_IRQ0_GSI_PIN,
        Arc::clone(&injected_interrupts),
    )
    .expect("spawn pit-irq0 thread for Linux boot");

    let started = Instant::now();
    let mut prev_uart_irq = false;
    let mut clean_shutdown = false;
    let mut halted = false;
    let mut recent_exits: VecDeque<VmExit> = VecDeque::with_capacity(MAX_RECENT_EXITS);

    while started.elapsed() < LINUX_BOOT_TIMEOUT {
        let exit = match vcpu.run() {
            Ok(exit) => exit,
            Err(err) => {
                let serial_now = sink.snapshot();
                let timer_diag = BootTimerDiagnostics {
                    ioapic: &ioapic,
                    pit: &pit,
                    irq0_pulses_delivered: pit_timer.pulses_delivered(),
                    injected_interrupts: injected_interrupts.load(Ordering::SeqCst),
                };
                pit_timer.stop();
                let diag = format_boot_failure_diagnostics(
                    &vcpu,
                    &serial_now,
                    &recent_exits,
                    halted,
                    &timer_diag,
                );
                panic!(
                    "Linux boot vcpu.run() failed after {:?}: {err}\n{diag}",
                    started.elapsed()
                );
            }
        };
        halted = matches!(exit, VmExit::Hlt);
        record_recent_exit(&mut recent_exits, exit);

        match exit {
            VmExit::Mmio {
                is_write: true,
                addr,
                size,
                value,
            } => {
                mmio_bus.write(addr, size, value);
            }
            VmExit::Mmio {
                is_write: false,
                addr,
                size,
                ..
            } => {
                let value = mmio_bus.read(addr, size);
                if let Some(last) = recent_exits.back_mut() {
                    *last = VmExit::Mmio {
                        is_write: false,
                        addr,
                        size,
                        value,
                    };
                }
                vcpu.complete_mmio_read(value)
                    .expect("complete MMIO read during Linux boot");
            }
            VmExit::Pio {
                direction: IoDirection::Out,
                port,
                size,
                value,
            } => {
                pio_bus.write(port, size, value);

                if kbd
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take_reset_requested()
                    || port92
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .take_reset_requested()
                {
                    clean_shutdown = true;
                    break;
                }

                maybe_pulse_uart_irq4(
                    &mut vm,
                    &uart,
                    &ioapic,
                    &mut prev_uart_irq,
                    &injected_interrupts,
                );
            }
            VmExit::Pio {
                direction: IoDirection::In,
                port,
                size,
                ..
            } => {
                let value = pio_bus.read(port, size);
                if let Some(last) = recent_exits.back_mut() {
                    *last = VmExit::Pio {
                        direction: IoDirection::In,
                        port,
                        size,
                        value,
                    };
                }
                let mut regs = vcpu.get_regs().expect("get_regs on PIO IN");
                regs.rax = inject_pio_in_rax(regs.rax, size, value).expect("inject PIO IN");
                vcpu.set_regs(&regs).expect("set_regs on PIO IN");

                maybe_pulse_uart_irq4(
                    &mut vm,
                    &uart,
                    &ioapic,
                    &mut prev_uart_irq,
                    &injected_interrupts,
                );
            }
            VmExit::IoapicEoi { vector } => {
                ioapic.lock().unwrap_or_else(|e| e.into_inner()).eoi(vector);
            }
            VmExit::Hlt => {
                std::thread::sleep(Duration::from_millis(1));
            }
            VmExit::Shutdown => {
                clean_shutdown = true;
                break;
            }
            VmExit::Unhandled { reason, detail } => {
                let serial_now = sink.snapshot();
                let timer_diag = BootTimerDiagnostics {
                    ioapic: &ioapic,
                    pit: &pit,
                    irq0_pulses_delivered: pit_timer.pulses_delivered(),
                    injected_interrupts: injected_interrupts.load(Ordering::SeqCst),
                };
                pit_timer.stop();
                let diag = format_boot_failure_diagnostics(
                    &vcpu,
                    &serial_now,
                    &recent_exits,
                    halted,
                    &timer_diag,
                );
                panic!(
                    "Linux boot stopped with VmExit::Unhandled(reason={reason}, detail={detail:?}) after {:?}\n{diag}",
                    started.elapsed()
                );
            }
        }
    }

    let timer_diag = BootTimerDiagnostics {
        ioapic: &ioapic,
        pit: &pit,
        irq0_pulses_delivered: pit_timer.pulses_delivered(),
        injected_interrupts: injected_interrupts.load(Ordering::SeqCst),
    };
    pit_timer.stop();

    let serial_out = sink.snapshot();
    if !clean_shutdown {
        let diag = format_boot_failure_diagnostics(
            &vcpu,
            &serial_out,
            &recent_exits,
            halted,
            &timer_diag,
        );
        panic!(
            "Linux boot did not cleanly shut down or reboot within {:?}\n{diag}",
            started.elapsed()
        );
    }
    if !contains_romi_init_ok(&serial_out) {
        let diag = format_boot_failure_diagnostics(
            &vcpu,
            &serial_out,
            &recent_exits,
            halted,
            &timer_diag,
        );
        panic!(
            "Linux boot serial log did not contain ROMI INIT OK after {:?}\n{diag}",
            started.elapsed()
        );
    }

    serial_out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_mode_conformance_sregs_satisfies_kvm_kernel_rules() {
        let initial = SpecialRegs {
            cr0: 0x6000_0010,
            ..SpecialRegs::default()
        };
        let sregs = configure_long_mode_sregs(initial, 0x1000, 0x4000);
        assert_eq!(check_sregs_kernel_rules(&sregs), Ok(()));
    }

    #[test]
    fn inject_pio_in_rax_updates_exact_width_and_preserves_upper_bits() {
        let base = 0x1122_3344_5566_7788;
        assert_eq!(
            inject_pio_in_rax(base, 1, 0xFFFF_FFAA),
            Ok(0x1122_3344_5566_77AA)
        );
        assert_eq!(
            inject_pio_in_rax(base, 2, 0xFFFF_BEEF),
            Ok(0x1122_3344_5566_BEEF)
        );
        assert_eq!(
            inject_pio_in_rax(base, 4, 0xCAFE_BABE),
            Ok(0x0000_0000_CAFE_BABE)
        );
        assert!(inject_pio_in_rax(base, 3, 0).is_err());
    }

    #[test]
    fn page_tables_and_idt_gate_encode_ioapic_lapic_and_64bit_vectors() {
        let mem = HostMemory::new_zeroed(9 * 4096).expect("alloc");
        setup_long_mode_page_tables_and_gdt(&mem, Some(0x8000));
        write_idt_gate_64(&mem, 0x7000, 0x24, 0x08, 0x0000_0000_0000_4300);

        let mut buf = [0_u8; 8];
        mem.read_at(0x2000 + 3 * 8, &mut buf).unwrap();
        assert_eq!(u64::from_le_bytes(buf), 0x8003);

        mem.read_at(0x8000 + 502 * 8, &mut buf).unwrap();
        assert_eq!(u64::from_le_bytes(buf), 0xFEC0_009B);

        mem.read_at(0x8000 + 503 * 8, &mut buf).unwrap();
        assert_eq!(u64::from_le_bytes(buf), 0xFEE0_009B);

        let mut gate = [0_u8; 16];
        mem.read_at(0x7000 + 0x24 * 16, &mut gate).unwrap();
        assert_eq!(u16::from_le_bytes([gate[0], gate[1]]), 0x4300);
        assert_eq!(u16::from_le_bytes([gate[2], gate[3]]), 0x0008);
        assert_eq!(gate[5], 0x8E);
    }

    #[test]
    fn contains_romi_init_ok_handles_crlf_and_serial_tail_bounds() {
        assert!(contains_romi_init_ok(
            b"[    0.42] Run /init\r\nROMI INIT OK\r\n"
        ));
        assert!(!contains_romi_init_ok(
            b"[    0.42] Kernel panic - not syncing"
        ));
        assert_eq!(format_serial_tail(b"abcdef", 4), "cdef");
        assert_eq!(format_serial_tail(b"abc", 10), "abc");
    }

    #[test]
    fn recent_exit_ring_keeps_last_16_and_formats_ports_addresses_and_sizes() {
        let mut ring = VecDeque::with_capacity(MAX_RECENT_EXITS);
        for i in 0_u32..20 {
            record_recent_exit(
                &mut ring,
                VmExit::Pio {
                    direction: IoDirection::Out,
                    port: 0x03F8,
                    size: 1,
                    value: i,
                },
            );
        }
        record_recent_exit(
            &mut ring,
            VmExit::Mmio {
                is_write: false,
                addr: 0xFEC0_0010,
                size: 4,
                value: 0xDEAD_BEEF,
            },
        );
        assert_eq!(ring.len(), MAX_RECENT_EXITS);

        let formatted = format_recent_exits(&ring);
        assert!(!formatted.contains("value=0x00000004"));
        assert!(formatted.contains("PioOut port=0x03f8 size=1 value=0x00000005"));
        assert!(
            formatted.contains("MmioRead addr=0x00000000fec00010 size=4 value=0x00000000deadbeef")
        );
    }
}
