#![forbid(unsafe_code)]

//! TEST-ONLY IN-MEMORY MOCK HYPERVISOR.
//!
//! This module exists solely under `#[cfg(test)]` to exercise the [`crate::conformance`]
//! trait contract on CI runners without `/dev/kvm` or Windows WHP. It is NOT a
//! hypervisor backend, must never be shipped outside tests, and does not satisfy
//! `M0-09` or `M0-10`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};

use crate::error::{HvError, HvResult};
use crate::memory::{validate_mapping, HostMemory, MemoryPermissions, MemoryRegion};
use crate::mmio_decode::{apply_mmio_read_to_regs, GpReg};
use crate::regs::{SpecialRegs, StandardRegs};
use crate::traits::{
    Hypervisor, InterruptInjector, InterruptMessage, IoDirection, Vcpu, VirtualMachine, VmConfig,
    VmExit,
};

const LAPIC_BASE: u64 = 0xFEE0_0000;
const LAPIC_END: u64 = 0xFEE0_1000;
const LAPIC_REG_EOI: u64 = 0x0B0;
const LAPIC_REG_SVR: u64 = 0x0F0;
const LAPIC_REG_LVT_TIMER: u64 = 0x320;
const LAPIC_REG_TICR: u64 = 0x380;
const LAPIC_REG_DCR: u64 = 0x3E0;

#[derive(Debug, Clone)]
struct MappedSlot {
    region: MemoryRegion,
    backing: HostMemory,
}

#[derive(Debug, Default)]
struct MockVmState {
    slots: BTreeMap<u32, MappedSlot>,
    vcpus: BTreeSet<u32>,
    lapic_enabled: bool,
    pending_interrupts: VecDeque<u8>,
}

/// Test-only in-memory implementation of [`Hypervisor`].
#[derive(Debug, Default)]
pub struct MockHypervisor;

impl MockHypervisor {
    pub fn new() -> Self {
        Self
    }
}

impl Hypervisor for MockHypervisor {
    type Vm = MockVm;

    fn name(&self) -> &'static str {
        "test-only-in-memory-mock"
    }

    fn create_vm_with_config(&self, config: VmConfig) -> HvResult<Self::Vm> {
        Ok(MockVm {
            state: Arc::new(Mutex::new(MockVmState {
                lapic_enabled: config.enable_lapic,
                ..MockVmState::default()
            })),
        })
    }
}

/// Test-only in-memory VM partition.
#[derive(Debug)]
pub struct MockVm {
    state: Arc<Mutex<MockVmState>>,
}

#[derive(Debug, Clone)]
struct MockInterruptInjector {
    state: Arc<Mutex<MockVmState>>,
}

fn push_mock_interrupt(state: &Mutex<MockVmState>, msg: InterruptMessage) -> HvResult<()> {
    let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
    if !guard.lapic_enabled {
        return Err(HvError::BackendFailure {
            code: 22,
            context: "inject_interrupt requires VmConfig::with_lapic()",
        });
    }
    guard.pending_interrupts.push_back(msg.vector);
    Ok(())
}

impl InterruptInjector for MockInterruptInjector {
    fn inject_interrupt(&self, msg: InterruptMessage) -> HvResult<()> {
        push_mock_interrupt(&self.state, msg)
    }
}

impl MockVm {
    pub fn drain_pending_interrupts(&self) -> Vec<u8> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pending_interrupts
            .drain(..)
            .collect()
    }
}

impl VirtualMachine for MockVm {
    type Vcpu = MockVcpu;

    fn map_memory(
        &mut self,
        slot: u32,
        guest_addr: u64,
        backing: HostMemory,
        perms: MemoryPermissions,
    ) -> HvResult<()> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let existing: Vec<MemoryRegion> = guard.slots.values().map(|s| s.region).collect();
        let candidate = MemoryRegion {
            slot,
            guest_addr,
            size: backing.len(),
            perms,
        };
        validate_mapping(&existing, &candidate)?;
        guard.slots.insert(
            slot,
            MappedSlot {
                region: candidate,
                backing,
            },
        );
        Ok(())
    }

    fn unmap_memory(&mut self, slot: u32) -> HvResult<()> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.slots.remove(&slot).is_none() {
            return Err(HvError::SlotNotMapped(slot));
        }
        Ok(())
    }

    fn create_vcpu(&mut self, id: u32) -> HvResult<Self::Vcpu> {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if !guard.vcpus.insert(id) {
            return Err(HvError::VcpuAlreadyExists(id));
        }
        Ok(MockVcpu {
            id,
            state: Arc::clone(&self.state),
            regs: StandardRegs::default(),
            sregs: SpecialRegs::default(),
            pending_mmio_read: None,
            lapic_svr: 0x0FF,
            lapic_lvt_timer: 0x0001_0000,
            lapic_ticr: 0,
            lapic_dcr: 0,
            lapic_timer_armed: false,
        })
    }

    fn inject_interrupt(&mut self, msg: InterruptMessage) -> HvResult<()> {
        push_mock_interrupt(&self.state, msg)
    }

    fn interrupt_injector(&self) -> Arc<dyn InterruptInjector> {
        Arc::new(MockInterruptInjector {
            state: Arc::clone(&self.state),
        })
    }
}

/// Test-only in-memory vCPU interpreting a minimal subset of x86/x86-64 opcodes.
#[derive(Debug)]
pub struct MockVcpu {
    id: u32,
    state: Arc<Mutex<MockVmState>>,
    regs: StandardRegs,
    sregs: SpecialRegs,
    pending_mmio_read: Option<(GpReg, bool, u8)>,
    lapic_svr: u32,
    lapic_lvt_timer: u32,
    lapic_ticr: u32,
    lapic_dcr: u32,
    lapic_timer_armed: bool,
}

fn gp_reg_from_u8(idx: u8) -> GpReg {
    match idx & 0x0F {
        0 => GpReg::Rax,
        1 => GpReg::Rcx,
        2 => GpReg::Rdx,
        3 => GpReg::Rbx,
        4 => GpReg::Rsp,
        5 => GpReg::Rbp,
        6 => GpReg::Rsi,
        7 => GpReg::Rdi,
        8 => GpReg::R8,
        9 => GpReg::R9,
        10 => GpReg::R10,
        11 => GpReg::R11,
        12 => GpReg::R12,
        13 => GpReg::R13,
        14 => GpReg::R14,
        _ => GpReg::R15,
    }
}

fn write_reg_value(regs: &mut StandardRegs, reg: GpReg, size: u8, value: u64) -> HvResult<()> {
    apply_mmio_read_to_regs(regs, reg, false, size, value)
}

fn read_reg_value(regs: &StandardRegs, reg: GpReg, high_byte: bool, size: u8) -> u64 {
    let raw = reg.read_u64(regs);
    match size {
        1 if high_byte => (raw >> 8) & 0xFF,
        1 => raw & 0xFF,
        2 => raw & 0xFFFF,
        4 => raw & 0xFFFF_FFFF,
        _ => raw,
    }
}

impl MockVcpu {
    fn fetch_u8(&self, addr: u64) -> HvResult<Option<u8>> {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        for mapped in guard.slots.values() {
            let Some(end) = mapped.region.end_addr() else {
                continue;
            };
            if addr < mapped.region.guest_addr || addr >= end {
                continue;
            }
            if !mapped.region.perms.execute && !mapped.region.perms.read {
                return Err(HvError::PermissionDenied {
                    addr,
                    access: "execute",
                });
            }
            let Ok(offset) = usize::try_from(addr - mapped.region.guest_addr) else {
                return Err(HvError::MemoryAccessOutOfBounds { addr, size: 1 });
            };
            let mut byte = [0_u8; 1];
            mapped.backing.read_at(offset, &mut byte)?;
            return Ok(Some(byte[0]));
        }
        Ok(None)
    }

    fn fetch_u16(&self, addr: u64) -> HvResult<Option<u16>> {
        let lo = self.fetch_u8(addr)?;
        let hi = self.fetch_u8(addr.saturating_add(1))?;
        match (lo, hi) {
            (Some(l), Some(h)) => Ok(Some(u16::from_le_bytes([l, h]))),
            _ => Ok(None),
        }
    }

    fn fetch_u32(&self, addr: u64) -> HvResult<Option<u32>> {
        let mut bytes = [0_u8; 4];
        for (i, slot) in bytes.iter_mut().enumerate() {
            let Some(b) = self.fetch_u8(addr.saturating_add(i as u64))? else {
                return Ok(None);
            };
            *slot = b;
        }
        Ok(Some(u32::from_le_bytes(bytes)))
    }

    fn fetch_u64(&self, addr: u64) -> HvResult<Option<u64>> {
        let mut bytes = [0_u8; 8];
        for (i, slot) in bytes.iter_mut().enumerate() {
            let Some(b) = self.fetch_u8(addr.saturating_add(i as u64))? else {
                return Ok(None);
            };
            *slot = b;
        }
        Ok(Some(u64::from_le_bytes(bytes)))
    }

    fn read_gpa_bytes(&self, addr: u64, out: &mut [u8]) -> HvResult<bool> {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        for mapped in guard.slots.values() {
            let Some(end) = mapped.region.end_addr() else {
                continue;
            };
            let Some(access_end) = addr.checked_add(out.len() as u64) else {
                return Ok(false);
            };
            if addr >= mapped.region.guest_addr && access_end <= end {
                let offset = usize::try_from(addr - mapped.region.guest_addr).map_err(|_| {
                    HvError::MemoryAccessOutOfBounds {
                        addr,
                        size: out.len(),
                    }
                })?;
                mapped.backing.read_at(offset, out)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn write_gpa_bytes(&self, addr: u64, data: &[u8]) -> HvResult<bool> {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        for mapped in guard.slots.values() {
            let Some(end) = mapped.region.end_addr() else {
                continue;
            };
            let Some(access_end) = addr.checked_add(data.len() as u64) else {
                return Ok(false);
            };
            if addr >= mapped.region.guest_addr && access_end <= end {
                if !mapped.region.perms.write {
                    return Err(HvError::PermissionDenied {
                        addr,
                        access: "write",
                    });
                }
                let offset = usize::try_from(addr - mapped.region.guest_addr).map_err(|_| {
                    HvError::MemoryAccessOutOfBounds {
                        addr,
                        size: data.len(),
                    }
                })?;
                mapped.backing.write_at(offset, data)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn is_long_mode(&self) -> bool {
        let cr0_ok = (self.sregs.cr0 & 0x8000_0001) == 0x8000_0001;
        let cr4_pae = (self.sregs.cr4 & (1 << 5)) != 0;
        let efer_lm = (self.sregs.efer & ((1 << 8) | (1 << 10))) == ((1 << 8) | (1 << 10));
        cr0_ok && cr4_pae && efer_lm && self.sregs.cs.l && !self.sregs.cs.db
    }

    fn translate_long_mode_2m(&self, vaddr: u64) -> HvResult<Option<u64>> {
        if self.sregs.gdt.limit < 23 || self.regs.rsp == 0 {
            return Ok(None);
        }
        let pml4_idx = (vaddr >> 39) & 0x1FF;
        let pdpt_idx = (vaddr >> 30) & 0x1FF;
        let pd_idx = (vaddr >> 21) & 0x1FF;

        let pml4_base = self.sregs.cr3 & !0xFFF;
        let Some(pml4e) = self.fetch_u64(pml4_base.saturating_add(pml4_idx * 8))? else {
            return Ok(None);
        };
        if (pml4e & 1) == 0 {
            return Ok(None);
        }

        let pdpt_base = pml4e & 0x000F_FFFF_FFFF_F000;
        let Some(pdpte) = self.fetch_u64(pdpt_base.saturating_add(pdpt_idx * 8))? else {
            return Ok(None);
        };
        if (pdpte & 1) == 0 {
            return Ok(None);
        }

        let pd_base = pdpte & 0x000F_FFFF_FFFF_F000;
        let Some(pde) = self.fetch_u64(pd_base.saturating_add(pd_idx * 8))? else {
            return Ok(None);
        };
        if (pde & 0x81) != 0x81 {
            return Ok(None);
        }

        let page_base = pde & 0x000F_FFFF_FFE0_0000;
        Ok(Some(page_base | (vaddr & 0x1F_FFFF)))
    }

    fn translate_vaddr(&self, long_mode: bool, vaddr: u64) -> HvResult<Option<u64>> {
        if long_mode {
            self.translate_long_mode_2m(vaddr)
        } else {
            Ok(Some(self.sregs.ds.base.wrapping_add(vaddr)))
        }
    }

    fn handle_lapic_mmio_write(&mut self, gpa: u64, value: u32) -> bool {
        let lapic_enabled = self
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .lapic_enabled;
        if !lapic_enabled || !(LAPIC_BASE..LAPIC_END).contains(&gpa) {
            return false;
        }
        match gpa - LAPIC_BASE {
            LAPIC_REG_EOI => {}
            LAPIC_REG_SVR => self.lapic_svr = value,
            LAPIC_REG_LVT_TIMER => self.lapic_lvt_timer = value,
            LAPIC_REG_DCR => self.lapic_dcr = value,
            LAPIC_REG_TICR => {
                self.lapic_ticr = value;
                let masked = (self.lapic_lvt_timer & 0x0001_0000) != 0;
                let apic_sw_enabled = (self.lapic_svr & 0x100) != 0;
                self.lapic_timer_armed = value > 0 && !masked && apic_sw_enabled;
            }
            _ => {}
        }
        true
    }

    fn handle_lapic_mmio_read(&self, gpa: u64) -> Option<u32> {
        let lapic_enabled = self
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .lapic_enabled;
        if !lapic_enabled || !(LAPIC_BASE..LAPIC_END).contains(&gpa) {
            return None;
        }
        Some(match gpa - LAPIC_BASE {
            LAPIC_REG_SVR => self.lapic_svr,
            LAPIC_REG_LVT_TIMER => self.lapic_lvt_timer,
            LAPIC_REG_TICR => self.lapic_ticr,
            LAPIC_REG_DCR => self.lapic_dcr,
            _ => 0,
        })
    }

    fn decode_mem_ea(
        &self,
        long_mode: bool,
        insn_gpa: u64,
        pos: &mut u64,
        modrm: u8,
        rex_b: bool,
    ) -> HvResult<Option<u64>> {
        let mod_bits = modrm >> 6;
        let rm = modrm & 0x07;
        if !long_mode {
            // Only supports `[bx]` (`rm == 7`) and `[si]` (`rm == 4`) with `mod == 0`.
            if mod_bits != 0 {
                return Ok(None);
            }
            let offset = match rm {
                4 => self.regs.rsi & 0xFFFF,
                7 => self.regs.rbx & 0xFFFF,
                _ => return Ok(None),
            };
            return self.translate_vaddr(false, offset);
        }

        let base_reg = gp_reg_from_u8(rm | if rex_b { 8 } else { 0 });
        if rm == 4 {
            // SIB byte (no index scaling in tests).
            let Some(sib) = self.fetch_u8(insn_gpa.wrapping_add(*pos))? else {
                return Ok(None);
            };
            *pos += 1;
            let sib_base = gp_reg_from_u8((sib & 0x07) | if rex_b { 8 } else { 0 });
            let disp = match mod_bits {
                1 => {
                    let Some(d) = self.fetch_u8(insn_gpa.wrapping_add(*pos))? else {
                        return Ok(None);
                    };
                    *pos += 1;
                    i64::from(d as i8)
                }
                2 => {
                    let Some(d) = self.fetch_u32(insn_gpa.wrapping_add(*pos))? else {
                        return Ok(None);
                    };
                    *pos += 4;
                    i64::from(d as i32)
                }
                _ => 0,
            };
            let vaddr = sib_base.read_u64(&self.regs).wrapping_add_signed(disp);
            return self.translate_vaddr(true, vaddr);
        }

        let disp = match mod_bits {
            0 if rm == 5 => return Ok(None),
            1 => {
                let Some(d) = self.fetch_u8(insn_gpa.wrapping_add(*pos))? else {
                    return Ok(None);
                };
                *pos += 1;
                i64::from(d as i8)
            }
            2 => {
                let Some(d) = self.fetch_u32(insn_gpa.wrapping_add(*pos))? else {
                    return Ok(None);
                };
                *pos += 4;
                i64::from(d as i32)
            }
            _ => 0,
        };
        let vaddr = base_reg.read_u64(&self.regs).wrapping_add_signed(disp);
        self.translate_vaddr(true, vaddr)
    }

    fn push_u64_long_mode(&mut self, value: u64) -> HvResult<bool> {
        let new_rsp = self.regs.rsp.wrapping_sub(8);
        let Some(gpa) = self.translate_vaddr(true, new_rsp)? else {
            return Ok(false);
        };
        if !self.write_gpa_bytes(gpa, &value.to_le_bytes())? {
            return Ok(false);
        }
        self.regs.rsp = new_rsp;
        Ok(true)
    }

    fn pop_u64_long_mode(&mut self) -> HvResult<Option<u64>> {
        let Some(gpa) = self.translate_vaddr(true, self.regs.rsp)? else {
            return Ok(None);
        };
        let mut buf = [0_u8; 8];
        if !self.read_gpa_bytes(gpa, &mut buf)? {
            return Ok(None);
        }
        self.regs.rsp = self.regs.rsp.wrapping_add(8);
        Ok(Some(u64::from_le_bytes(buf)))
    }

    fn try_deliver_interrupt_64(&mut self, next_rip: u64) -> HvResult<bool> {
        if (self.regs.rflags & 0x200) == 0 {
            return Ok(false);
        }

        let vector = {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if !guard.lapic_enabled {
                return Ok(false);
            }
            if guard.pending_interrupts.is_empty() && self.lapic_timer_armed {
                self.lapic_timer_armed = false;
                let timer_vec = (self.lapic_lvt_timer & 0xFF) as u8;
                guard.pending_interrupts.push_back(timer_vec);
            }
            guard.pending_interrupts.pop_front()
        };

        let Some(vec) = vector else {
            return Ok(false);
        };

        let entry_offset = u16::from(vec).saturating_mul(16);
        if entry_offset.saturating_add(15) > self.sregs.idt.limit {
            return Ok(false);
        }
        let idt_vaddr = self.sregs.idt.base.saturating_add(u64::from(entry_offset));
        let Some(idt_gpa) = self.translate_vaddr(true, idt_vaddr)? else {
            return Ok(false);
        };
        let mut gate = [0_u8; 16];
        if !self.read_gpa_bytes(idt_gpa, &mut gate)? {
            return Ok(false);
        }
        let type_attr = gate[5];
        if (type_attr & 0x80) == 0 {
            return Ok(false);
        }

        let handler_lo = u64::from(u16::from_le_bytes([gate[0], gate[1]]));
        let gate_sel = u16::from_le_bytes([gate[2], gate[3]]);
        let handler_mid = u64::from(u16::from_le_bytes([gate[6], gate[7]])) << 16;
        let handler_hi =
            u64::from(u32::from_le_bytes([gate[8], gate[9], gate[10], gate[11]])) << 32;
        let handler = handler_lo | handler_mid | handler_hi;

        let old_rsp = self.regs.rsp;
        self.regs.rsp &= !0x0F;
        let old_ss = u64::from(self.sregs.ss.selector);
        let old_cs = u64::from(self.sregs.cs.selector);
        let old_rflags = self.regs.rflags;

        if !self.push_u64_long_mode(old_ss)?
            || !self.push_u64_long_mode(old_rsp)?
            || !self.push_u64_long_mode(old_rflags)?
            || !self.push_u64_long_mode(old_cs)?
            || !self.push_u64_long_mode(next_rip)?
        {
            return Ok(false);
        }

        // Interrupt gate (0xE) clears IF.
        if (type_attr & 0x0F) == 0x0E {
            self.regs.rflags &= !0x200;
        }
        self.sregs.cs.selector = gate_sel;
        self.regs.rip = handler;
        Ok(true)
    }
}

impl Vcpu for MockVcpu {
    fn id(&self) -> u32 {
        self.id
    }

    fn run(&mut self) -> HvResult<VmExit> {
        const MAX_INTERNAL_STEPS: usize = 512;
        self.pending_mmio_read = None;

        let long_mode = self.is_long_mode();
        for _ in 0..MAX_INTERNAL_STEPS {
            let linear_rip = if long_mode {
                let Some(phys) = self.translate_long_mode_2m(self.regs.rip)? else {
                    return Ok(VmExit::Shutdown);
                };
                phys
            } else {
                self.sregs.cs.base.wrapping_add(self.regs.rip)
            };

            let mut pos = 0_u64;
            let mut has_66 = false;
            let mut has_rex = false;
            let mut rex_w = false;
            let mut rex_r = false;
            let mut rex_b = false;

            loop {
                let Some(b) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                    return Ok(VmExit::Shutdown);
                };
                if b == 0x66 {
                    has_66 = true;
                    pos += 1;
                } else {
                    break;
                }
            }
            if long_mode {
                let Some(b) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                    return Ok(VmExit::Shutdown);
                };
                if (0x40..=0x4F).contains(&b) {
                    has_rex = true;
                    rex_w = (b & 0x08) != 0;
                    rex_r = (b & 0x04) != 0;
                    rex_b = (b & 0x01) != 0;
                    pos += 1;
                }
            }

            let Some(op) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                return Ok(VmExit::Shutdown);
            };
            pos += 1;

            let word_size: u8 = if long_mode {
                if rex_w {
                    8
                } else if has_66 {
                    2
                } else {
                    4
                }
            } else if has_66 {
                4
            } else {
                2
            };

            match op {
                // MOV r8, imm8 (0xB0..=0xB7)
                0xB0..=0xB7 => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    let idx = (op - 0xB0) | if rex_b { 8 } else { 0 };
                    let reg = gp_reg_from_u8(idx);
                    write_reg_value(&mut self.regs, reg, 1, u64::from(imm))?;
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // MOV r{16,32,64}, imm{16,32,64} (0xB8..=0xBF)
                0xB8..=0xBF => {
                    let idx = (op - 0xB8) | if rex_b { 8 } else { 0 };
                    let reg = gp_reg_from_u8(idx);
                    let imm = match word_size {
                        2 => {
                            let Some(v) = self.fetch_u16(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 2;
                            u64::from(v)
                        }
                        4 => {
                            let Some(v) = self.fetch_u32(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 4;
                            u64::from(v)
                        }
                        8 => {
                            let Some(v) = self.fetch_u64(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 8;
                            v
                        }
                        _ => unreachable!(),
                    };
                    write_reg_value(&mut self.regs, reg, word_size, imm)?;
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // PUSH reg64 (0x50..=0x57)
                0x50..=0x57 if long_mode => {
                    let reg = gp_reg_from_u8((op - 0x50) | if rex_b { 8 } else { 0 });
                    let val = reg.read_u64(&self.regs);
                    if !self.push_u64_long_mode(val)? {
                        return Ok(VmExit::Shutdown);
                    }
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // POP reg64 (0x58..=0x5F)
                0x58..=0x5F if long_mode => {
                    let reg = gp_reg_from_u8((op - 0x58) | if rex_b { 8 } else { 0 });
                    let Some(val) = self.pop_u64_long_mode()? else {
                        return Ok(VmExit::Shutdown);
                    };
                    write_reg_value(&mut self.regs, reg, 8, val)?;
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // XOR r/m, r (0x31)
                0x31 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    if (modrm >> 6) != 0b11 {
                        return Ok(VmExit::Unhandled {
                            reason: u32::from(op),
                            detail: "mock supports register-direct XOR only",
                        });
                    }
                    let src = gp_reg_from_u8(((modrm >> 3) & 0x07) | if rex_r { 8 } else { 0 });
                    let dst = gp_reg_from_u8((modrm & 0x07) | if rex_b { 8 } else { 0 });
                    let res = src.read_u64(&self.regs) ^ dst.read_u64(&self.regs);
                    write_reg_value(&mut self.regs, dst, word_size, res)?;
                    if res == 0 {
                        self.regs.rflags |= 0x40;
                    } else {
                        self.regs.rflags &= !0x40;
                    }
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // INC SI (16-bit real mode)
                0x46 if !long_mode => {
                    let next_si = (self.regs.rsi as u16).wrapping_add(1);
                    self.regs.rsi = (self.regs.rsi & !0xFFFF) | u64::from(next_si);
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // CMP byte ptr [reg], imm8 (0x80 /7)
                0x80 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    if ((modrm >> 3) & 0x07) != 7 || (modrm >> 6) == 0b11 {
                        return Ok(VmExit::Unhandled {
                            reason: u32::from(op),
                            detail: "mock supports 0x80 /7 memory compare only",
                        });
                    }
                    let Some(gpa) =
                        self.decode_mem_ea(long_mode, linear_rip, &mut pos, modrm, rex_b)?
                    else {
                        return Ok(VmExit::Shutdown);
                    };
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    let mut byte = [0_u8; 1];
                    if !self.read_gpa_bytes(gpa, &mut byte)? {
                        return Ok(VmExit::Shutdown);
                    }
                    if byte[0] == imm {
                        self.regs.rflags |= 0x40;
                    } else {
                        self.regs.rflags &= !0x40;
                    }
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // JZ rel8 (0x74) / JNE rel8 (0x75)
                0x74 | 0x75 => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    let rel = imm as i8;
                    let next = self.regs.rip.wrapping_add(pos);
                    let zf = (self.regs.rflags & 0x40) != 0;
                    let take = if op == 0x74 { zf } else { !zf };
                    self.regs.rip = if take {
                        next.wrapping_add_signed(i64::from(rel))
                    } else {
                        next
                    };
                }
                // JMP rel8
                0xEB => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    let rel = imm as i8;
                    let next = self.regs.rip.wrapping_add(pos);
                    self.regs.rip = next.wrapping_add_signed(i64::from(rel));
                }
                // TEST BL, BL (ModRM 0xDB)
                0x84 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    if modrm != 0xDB {
                        return Ok(VmExit::Unhandled {
                            reason: u32::from(op),
                            detail: "mock supports ModRM 0xDB (test bl, bl) only",
                        });
                    }
                    if (self.regs.rbx & 0xFF) == 0 {
                        self.regs.rflags |= 0x40;
                    } else {
                        self.regs.rflags &= !0x40;
                    }
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // TEST AL, imm8
                0xA8 => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    if ((self.regs.rax as u8) & imm) == 0 {
                        self.regs.rflags |= 0x40;
                    } else {
                        self.regs.rflags &= !0x40;
                    }
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // IN AL, DX
                0xEC => {
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    return Ok(VmExit::Pio {
                        direction: IoDirection::In,
                        port: (self.regs.rdx & 0xFFFF) as u16,
                        size: 1,
                        value: 0,
                    });
                }
                // OUT DX, AL
                0xEE => {
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    return Ok(VmExit::Pio {
                        direction: IoDirection::Out,
                        port: (self.regs.rdx & 0xFFFF) as u16,
                        size: 1,
                        value: (self.regs.rax & 0xFF) as u32,
                    });
                }
                // MOV r/m, r (0x88 | 0x89)
                0x88 | 0x89 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    let size = if op == 0x88 { 1 } else { word_size };
                    let reg_bits = (modrm >> 3) & 0x07;
                    let high_byte = size == 1 && !has_rex && reg_bits >= 4;
                    let src_reg = if high_byte {
                        gp_reg_from_u8(reg_bits - 4)
                    } else {
                        gp_reg_from_u8(reg_bits | if rex_r { 8 } else { 0 })
                    };
                    let val = read_reg_value(&self.regs, src_reg, high_byte, size);

                    if (modrm >> 6) == 0b11 {
                        let dst_bits = modrm & 0x07;
                        let dst_reg = gp_reg_from_u8(dst_bits | if rex_b { 8 } else { 0 });
                        write_reg_value(&mut self.regs, dst_reg, size, val)?;
                        self.regs.rip = self.regs.rip.wrapping_add(pos);
                        continue;
                    }

                    let Some(gpa) =
                        self.decode_mem_ea(long_mode, linear_rip, &mut pos, modrm, rex_b)?
                    else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    let raw_bytes = val.to_le_bytes();
                    if self.handle_lapic_mmio_write(gpa, val as u32) {
                        continue;
                    }
                    if self.write_gpa_bytes(gpa, &raw_bytes[..usize::from(size)])? {
                        continue;
                    }
                    return Ok(VmExit::Mmio {
                        is_write: true,
                        addr: gpa,
                        size,
                        value: val,
                    });
                }
                // MOV r, r/m (0x8A | 0x8B)
                0x8A | 0x8B => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    let size = if op == 0x8A { 1 } else { word_size };
                    let reg_bits = (modrm >> 3) & 0x07;
                    let high_byte = size == 1 && !has_rex && reg_bits >= 4;
                    let dest_reg = if high_byte {
                        gp_reg_from_u8(reg_bits - 4)
                    } else {
                        gp_reg_from_u8(reg_bits | if rex_r { 8 } else { 0 })
                    };

                    if (modrm >> 6) == 0b11 {
                        let src_reg = gp_reg_from_u8((modrm & 0x07) | if rex_b { 8 } else { 0 });
                        let val = read_reg_value(&self.regs, src_reg, false, size);
                        apply_mmio_read_to_regs(&mut self.regs, dest_reg, high_byte, size, val)?;
                        self.regs.rip = self.regs.rip.wrapping_add(pos);
                        continue;
                    }

                    let Some(gpa) =
                        self.decode_mem_ea(long_mode, linear_rip, &mut pos, modrm, rex_b)?
                    else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    if let Some(lapic_val) = self.handle_lapic_mmio_read(gpa) {
                        apply_mmio_read_to_regs(
                            &mut self.regs,
                            dest_reg,
                            high_byte,
                            size,
                            u64::from(lapic_val),
                        )?;
                        continue;
                    }
                    let mut buf = [0_u8; 8];
                    if self.read_gpa_bytes(gpa, &mut buf[..usize::from(size)])? {
                        apply_mmio_read_to_regs(
                            &mut self.regs,
                            dest_reg,
                            high_byte,
                            size,
                            u64::from_le_bytes(buf),
                        )?;
                        continue;
                    }
                    self.pending_mmio_read = Some((dest_reg, high_byte, size));
                    return Ok(VmExit::Mmio {
                        is_write: false,
                        addr: gpa,
                        size,
                        value: 0,
                    });
                }
                // MOV r/m, imm (0xC6 /0 | 0xC7 /0)
                0xC6 | 0xC7 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    if ((modrm >> 3) & 0x07) != 0 || (modrm >> 6) == 0b11 {
                        return Ok(VmExit::Unhandled {
                            reason: u32::from(op),
                            detail: "mock supports C6/C7 /0 memory operand only",
                        });
                    }
                    let Some(gpa) =
                        self.decode_mem_ea(long_mode, linear_rip, &mut pos, modrm, rex_b)?
                    else {
                        return Ok(VmExit::Shutdown);
                    };
                    let size = if op == 0xC6 { 1 } else { word_size };
                    let val = match size {
                        1 => {
                            let Some(v) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 1;
                            u64::from(v)
                        }
                        2 => {
                            let Some(v) = self.fetch_u16(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 2;
                            u64::from(v)
                        }
                        4 => {
                            let Some(v) = self.fetch_u32(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 4;
                            u64::from(v)
                        }
                        8 => {
                            let Some(v) = self.fetch_u32(linear_rip.wrapping_add(pos))? else {
                                return Ok(VmExit::Shutdown);
                            };
                            pos += 4;
                            i64::from(v as i32) as u64
                        }
                        _ => unreachable!(),
                    };
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    if self.handle_lapic_mmio_write(gpa, val as u32) {
                        continue;
                    }
                    let raw = val.to_le_bytes();
                    if self.write_gpa_bytes(gpa, &raw[..usize::from(size)])? {
                        continue;
                    }
                    return Ok(VmExit::Mmio {
                        is_write: true,
                        addr: gpa,
                        size,
                        value: val,
                    });
                }
                // CLI (0xFA) / STI (0xFB)
                0xFA => {
                    self.regs.rflags &= !0x200;
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                0xFB => {
                    self.regs.rflags |= 0x200;
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                }
                // IRETQ (0x48 0xCF in 64-bit long mode)
                0xCF if long_mode && rex_w => {
                    let Some(ret_rip) = self.pop_u64_long_mode()? else {
                        return Ok(VmExit::Shutdown);
                    };
                    let Some(ret_cs) = self.pop_u64_long_mode()? else {
                        return Ok(VmExit::Shutdown);
                    };
                    let Some(ret_rflags) = self.pop_u64_long_mode()? else {
                        return Ok(VmExit::Shutdown);
                    };
                    let Some(ret_rsp) = self.pop_u64_long_mode()? else {
                        return Ok(VmExit::Shutdown);
                    };
                    let Some(ret_ss) = self.pop_u64_long_mode()? else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rip = ret_rip;
                    self.sregs.cs.selector = ret_cs as u16;
                    self.regs.rflags = ret_rflags;
                    self.regs.rsp = ret_rsp;
                    self.sregs.ss.selector = ret_ss as u16;
                }
                // HLT
                0xF4 => {
                    let next_rip = self.regs.rip.wrapping_add(pos);
                    if long_mode && self.try_deliver_interrupt_64(next_rip)? {
                        continue;
                    }
                    self.regs.rip = next_rip;
                    return Ok(VmExit::Hlt);
                }
                // Two-byte opcodes (e.g., UD2 -> Shutdown when IDT empty)
                0x0F => {
                    let Some(op2) = self.fetch_u8(linear_rip.wrapping_add(pos))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    pos += 1;
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    if op2 == 0x0B && self.sregs.idt.limit == 0 {
                        return Ok(VmExit::Shutdown);
                    }
                    return Ok(VmExit::Unhandled {
                        reason: (0x0F_u32 << 8) | u32::from(op2),
                        detail: "unhandled two-byte opcode in test mock",
                    });
                }
                other => {
                    self.regs.rip = self.regs.rip.wrapping_add(pos);
                    return Ok(VmExit::Unhandled {
                        reason: u32::from(other),
                        detail: "unhandled opcode in test mock",
                    });
                }
            }
        }

        Ok(VmExit::Unhandled {
            reason: 0xFFFF,
            detail: "mock internal step cap reached",
        })
    }

    fn complete_mmio_read(&mut self, value: u64) -> HvResult<()> {
        let Some((dest, high_byte, size)) = self.pending_mmio_read.take() else {
            return Err(HvError::BackendFailure {
                code: -1,
                context: "complete_mmio_read called without pending mock MMIO read",
            });
        };
        apply_mmio_read_to_regs(&mut self.regs, dest, high_byte, size, value)
    }

    fn get_regs(&self) -> HvResult<StandardRegs> {
        Ok(self.regs)
    }

    fn set_regs(&mut self, regs: &StandardRegs) -> HvResult<()> {
        self.pending_mmio_read = None;
        self.regs = *regs;
        Ok(())
    }

    fn get_sregs(&self) -> HvResult<SpecialRegs> {
        Ok(self.sregs)
    }

    fn set_sregs(&mut self, sregs: &SpecialRegs) -> HvResult<()> {
        self.sregs = *sregs;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conformance::run_conformance_suite;

    #[test]
    fn conformance_suite_passes_against_test_only_mock() {
        let mock = MockHypervisor::new();
        assert_eq!(mock.name(), "test-only-in-memory-mock");
        run_conformance_suite(&mock);
    }

    #[test]
    fn mock_emits_shutdown_and_unhandled_exits() {
        let mock = MockHypervisor::new();
        let mut vm = mock.create_vm().expect("create vm");

        #[rustfmt::skip]
        let code: &[u8] = &[
            0x90,       // nop -> unhandled opcode in mock
            0x0F, 0x0B, // ud2 with zeroed IDT -> triple-fault shutdown
        ];
        let mem = HostMemory::new_zeroed(4096).expect("alloc");
        mem.write_at(0, code).expect("write");
        let map_res = vm.map_memory(0, 0, mem, MemoryPermissions::READ_WRITE_EXEC);
        assert_eq!(map_res, Ok(()));

        let mut vcpu = vm.create_vcpu(0).expect("vcpu");
        let exit1 = vcpu.run().expect("unhandled run");
        assert!(matches!(exit1, VmExit::Unhandled { reason: 0x90, .. }));
        assert_eq!(vcpu.run().expect("shutdown run"), VmExit::Shutdown);
    }

    #[test]
    fn lsr_poll_loop_waits_while_thre_zero_and_completes_when_ready() {
        use romi_devices::{PortIoBus, PortIoDevice, PortRange};

        struct DelayedReadyUart {
            lsr_reads: usize,
            thre_after: usize,
            out: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
        }

        impl PortIoDevice for DelayedReadyUart {
            fn port_read(&mut self, offset: u16, _size: u8) -> u32 {
                if offset == 5 {
                    self.lsr_reads += 1;
                    if self.lsr_reads >= self.thre_after {
                        0x60
                    } else {
                        0x00
                    }
                } else {
                    0
                }
            }

            fn port_write(&mut self, offset: u16, _size: u8, value: u32) {
                if offset == 0 {
                    self.out
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push((value & 0xFF) as u8);
                }
            }
        }

        #[rustfmt::skip]
        let payload: &[u8] = &[
            0xBE, 0x00, 0x01, // mov si, 0x0100
            0x8A, 0x1C,       // mov bl, [si]
            0x84, 0xDB,       // test bl, bl
            0x74, 0x11,       // jz done
            0xBA, 0xFD, 0x03, // mov dx, 0x03FD
            0xEC,             // in al, dx
            0xA8, 0x20,       // test al, 0x20
            0x74, 0xFB,       // jz wait_thre
            0xBA, 0xF8, 0x03, // mov dx, 0x03F8
            0x88, 0xD8,       // mov al, bl
            0xEE,             // out dx, al
            0x46,             // inc si
            0xEB, 0xE9,       // jmp next_char
            0xF4,             // hlt
        ];

        let mock = MockHypervisor::new();
        let mut vm = mock.create_vm().expect("create vm");
        let mem = HostMemory::new_zeroed(4096).expect("alloc");
        mem.write_at(0, payload).expect("write code");
        mem.write_at(0x0100, b"A\0").expect("write string");
        vm.map_memory(0, 0, mem, MemoryPermissions::READ_WRITE_EXEC)
            .expect("map");

        let mut vcpu = vm.create_vcpu(0).expect("vcpu");
        let mut sregs = vcpu.get_sregs().expect("sregs");
        sregs.cs.limit = 0xFFFF;
        sregs.cs.present = true;
        vcpu.set_sregs(&sregs).expect("set sregs");
        vcpu.set_regs(&StandardRegs {
            rip: 0,
            rflags: 0x0002,
            ..StandardRegs::default()
        })
        .expect("set regs");

        let captured = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut bus = PortIoBus::new();
        bus.register(
            PortRange::new(0x03F8, 8).unwrap(),
            Box::new(DelayedReadyUart {
                lsr_reads: 0,
                thre_after: 3,
                out: std::sync::Arc::clone(&captured),
            }),
        )
        .unwrap();

        let stats =
            crate::conformance::run_until_halt(&mut vcpu, &mut bus).expect("run until halt");
        assert_eq!(stats.pio_in, 3);
        assert_eq!(stats.pio_out, 1);
        assert_eq!(*captured.lock().unwrap_or_else(|e| e.into_inner()), b"A");
    }
}
