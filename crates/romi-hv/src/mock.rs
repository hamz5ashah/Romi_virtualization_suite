#![forbid(unsafe_code)]

//! TEST-ONLY IN-MEMORY MOCK HYPERVISOR.
//!
//! This module exists solely under `#[cfg(test)]` to exercise the [`crate::conformance`]
//! trait contract on CI runners without `/dev/kvm` or Windows WHP. It is NOT a
//! hypervisor backend, must never be shipped outside tests, and does not satisfy
//! `M0-09` or `M0-10`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use crate::error::{HvError, HvResult};
use crate::memory::{validate_mapping, HostMemory, MemoryPermissions, MemoryRegion};
use crate::regs::{SpecialRegs, StandardRegs};
use crate::traits::{Hypervisor, IoDirection, Vcpu, VirtualMachine, VmExit};

#[derive(Debug, Clone)]
struct MappedSlot {
    region: MemoryRegion,
    backing: HostMemory,
}

#[derive(Debug, Default)]
struct MockVmState {
    slots: BTreeMap<u32, MappedSlot>,
    vcpus: BTreeSet<u32>,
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

    fn create_vm(&self) -> HvResult<Self::Vm> {
        Ok(MockVm {
            state: Arc::new(Mutex::new(MockVmState::default())),
        })
    }
}

/// Test-only in-memory VM partition.
#[derive(Debug)]
pub struct MockVm {
    state: Arc<Mutex<MockVmState>>,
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
        })
    }
}

/// Test-only in-memory vCPU interpreting a minimal subset of x86 real-mode opcodes.
#[derive(Debug)]
pub struct MockVcpu {
    id: u32,
    state: Arc<Mutex<MockVmState>>,
    regs: StandardRegs,
    sregs: SpecialRegs,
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

    fn read_gpa_u64(&self, addr: u64) -> HvResult<Option<u64>> {
        let mut bytes = [0_u8; 8];
        for (i, slot) in bytes.iter_mut().enumerate() {
            let Some(b) = self.fetch_u8(addr.saturating_add(i as u64))? else {
                return Ok(None);
            };
            *slot = b;
        }
        Ok(Some(u64::from_le_bytes(bytes)))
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
        let Some(pml4e) = self.read_gpa_u64(pml4_base.saturating_add(pml4_idx * 8))? else {
            return Ok(None);
        };
        if (pml4e & 1) == 0 {
            return Ok(None);
        }

        let pdpt_base = pml4e & 0x000F_FFFF_FFFF_F000;
        let Some(pdpte) = self.read_gpa_u64(pdpt_base.saturating_add(pdpt_idx * 8))? else {
            return Ok(None);
        };
        if (pdpte & 1) == 0 {
            return Ok(None);
        }

        let pd_base = pdpte & 0x000F_FFFF_FFFF_F000;
        let Some(pde) = self.read_gpa_u64(pd_base.saturating_add(pd_idx * 8))? else {
            return Ok(None);
        };
        if (pde & 0x81) != 0x81 {
            return Ok(None);
        }

        let page_base = pde & 0x000F_FFFF_FFE0_0000;
        Ok(Some(page_base | (vaddr & 0x1F_FFFF)))
    }

    fn is_gpa_mapped(&self, addr: u64) -> bool {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        for mapped in guard.slots.values() {
            let Some(end) = mapped.region.end_addr() else {
                continue;
            };
            if addr >= mapped.region.guest_addr && addr < end {
                return true;
            }
        }
        false
    }
}

impl Vcpu for MockVcpu {
    fn id(&self) -> u32 {
        self.id
    }

    fn run(&mut self) -> HvResult<VmExit> {
        const MAX_INTERNAL_STEPS: usize = 256;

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
            let Some(op) = self.fetch_u8(linear_rip)? else {
                return Ok(VmExit::Shutdown);
            };

            match op {
                // MOV AL, imm8
                0xB0 => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rax = (self.regs.rax & !0xFF) | u64::from(imm);
                    self.regs.rip = self.regs.rip.wrapping_add(2);
                }
                // MOV BX, imm16
                0xBB => {
                    let Some(imm) = self.fetch_u16(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rbx = (self.regs.rbx & !0xFFFF) | u64::from(imm);
                    self.regs.rip = self.regs.rip.wrapping_add(3);
                }
                // MOV SI, imm16
                0xBE => {
                    let Some(imm) = self.fetch_u16(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rsi = (self.regs.rsi & !0xFFFF) | u64::from(imm);
                    self.regs.rip = self.regs.rip.wrapping_add(3);
                }
                // MOV EDX, imm32 (64-bit) / MOV DX, imm16 (16-bit)
                0xBA => {
                    if long_mode {
                        let Some(imm) = self.fetch_u32(linear_rip.wrapping_add(1))? else {
                            return Ok(VmExit::Shutdown);
                        };
                        self.regs.rdx = u64::from(imm);
                        self.regs.rip = self.regs.rip.wrapping_add(5);
                    } else {
                        let Some(imm) = self.fetch_u16(linear_rip.wrapping_add(1))? else {
                            return Ok(VmExit::Shutdown);
                        };
                        self.regs.rdx = (self.regs.rdx & !0xFFFF) | u64::from(imm);
                        self.regs.rip = self.regs.rip.wrapping_add(3);
                    }
                }
                // INC SI (16-bit real mode)
                0x46 if !long_mode => {
                    let next_si = (self.regs.rsi as u16).wrapping_add(1);
                    self.regs.rsi = (self.regs.rsi & !0xFFFF) | u64::from(next_si);
                    self.regs.rip = self.regs.rip.wrapping_add(1);
                }
                // JZ rel8
                0x74 => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    let rel = imm as i8;
                    let next = self.regs.rip.wrapping_add(2);
                    if (self.regs.rflags & 0x40) != 0 {
                        self.regs.rip = next.wrapping_add_signed(i64::from(rel));
                    } else {
                        self.regs.rip = next;
                    }
                }
                // JMP rel8
                0xEB => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    let rel = imm as i8;
                    let next = self.regs.rip.wrapping_add(2);
                    self.regs.rip = next.wrapping_add_signed(i64::from(rel));
                }
                // TEST BL, BL (ModRM 0xDB)
                0x84 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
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
                    self.regs.rip = self.regs.rip.wrapping_add(2);
                }
                // TEST AL, imm8
                0xA8 => {
                    let Some(imm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    if ((self.regs.rax as u8) & imm) == 0 {
                        self.regs.rflags |= 0x40;
                    } else {
                        self.regs.rflags &= !0x40;
                    }
                    self.regs.rip = self.regs.rip.wrapping_add(2);
                }
                // IN AL, DX
                0xEC => {
                    self.regs.rip = self.regs.rip.wrapping_add(1);
                    return Ok(VmExit::Pio {
                        direction: IoDirection::In,
                        port: (self.regs.rdx & 0xFFFF) as u16,
                        size: 1,
                        value: 0,
                    });
                }
                // OUT DX, AL
                0xEE => {
                    self.regs.rip = self.regs.rip.wrapping_add(1);
                    return Ok(VmExit::Pio {
                        direction: IoDirection::Out,
                        port: (self.regs.rdx & 0xFFFF) as u16,
                        size: 1,
                        value: (self.regs.rax & 0xFF) as u32,
                    });
                }
                // MOV byte ptr [BX], AL (ModRM 0x07) | MOV AL, BL (ModRM 0xD8)
                0x88 => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    match modrm {
                        0x07 => {
                            let addr = self.sregs.ds.base.wrapping_add(self.regs.rbx & 0xFFFF);
                            self.regs.rip = self.regs.rip.wrapping_add(2);
                            if !self.is_gpa_mapped(addr) {
                                return Ok(VmExit::Mmio {
                                    is_write: true,
                                    addr,
                                    size: 1,
                                    value: self.regs.rax & 0xFF,
                                });
                            }
                            return Ok(VmExit::Unhandled {
                                reason: u32::from(op),
                                detail: "mock only intercepts unmapped MMIO writes",
                            });
                        }
                        0xD8 => {
                            self.regs.rax = (self.regs.rax & !0xFF) | (self.regs.rbx & 0xFF);
                            self.regs.rip = self.regs.rip.wrapping_add(2);
                        }
                        _ => {
                            return Ok(VmExit::Unhandled {
                                reason: u32::from(op),
                                detail: "mock supports ModRM 0x07 ([bx]) and 0xD8 (al, bl) only",
                            });
                        }
                    }
                }
                // MOV AL, byte ptr [BX] (ModRM 0x07) | MOV BL, byte ptr [SI] (ModRM 0x1C)
                0x8A => {
                    let Some(modrm) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    match modrm {
                        0x07 => {
                            let addr = self.sregs.ds.base.wrapping_add(self.regs.rbx & 0xFFFF);
                            self.regs.rip = self.regs.rip.wrapping_add(2);
                            if !self.is_gpa_mapped(addr) {
                                return Ok(VmExit::Mmio {
                                    is_write: false,
                                    addr,
                                    size: 1,
                                    value: 0,
                                });
                            }
                            return Ok(VmExit::Unhandled {
                                reason: u32::from(op),
                                detail: "mock only intercepts unmapped MMIO reads",
                            });
                        }
                        0x1C => {
                            let addr = self.sregs.ds.base.wrapping_add(self.regs.rsi & 0xFFFF);
                            let Some(val) = self.fetch_u8(addr)? else {
                                return Ok(VmExit::Shutdown);
                            };
                            self.regs.rbx = (self.regs.rbx & !0xFF) | u64::from(val);
                            self.regs.rip = self.regs.rip.wrapping_add(2);
                        }
                        _ => {
                            return Ok(VmExit::Unhandled {
                                reason: u32::from(op),
                                detail: "mock supports ModRM 0x07 ([bx]) and 0x1C ([si]) only",
                            });
                        }
                    }
                }
                // HLT
                0xF4 => {
                    self.regs.rip = self.regs.rip.wrapping_add(1);
                    return Ok(VmExit::Hlt);
                }
                // Two-byte opcodes (e.g., UD2 -> Shutdown when IDT empty)
                0x0F => {
                    let Some(op2) = self.fetch_u8(linear_rip.wrapping_add(1))? else {
                        return Ok(VmExit::Shutdown);
                    };
                    self.regs.rip = self.regs.rip.wrapping_add(2);
                    if op2 == 0x0B && self.sregs.idt.limit == 0 {
                        return Ok(VmExit::Shutdown);
                    }
                    return Ok(VmExit::Unhandled {
                        reason: (0x0F_u32 << 8) | u32::from(op2),
                        detail: "unhandled two-byte opcode in test mock",
                    });
                }
                other => {
                    self.regs.rip = self.regs.rip.wrapping_add(1);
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

    fn get_regs(&self) -> HvResult<StandardRegs> {
        Ok(self.regs)
    }

    fn set_regs(&mut self, regs: &StandardRegs) -> HvResult<()> {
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
