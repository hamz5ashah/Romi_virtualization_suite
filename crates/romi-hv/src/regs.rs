#![forbid(unsafe_code)]

/// x86-64 general-purpose registers, instruction pointer, and flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StandardRegs {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rsp: u64,
    pub rbp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub rflags: u64,
}

/// x86 segment selector and cached descriptor attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SegmentReg {
    pub base: u64,
    pub limit: u32,
    pub selector: u16,
    pub type_: u8,
    pub present: bool,
    pub dpl: u8,
    pub db: bool,
    pub s: bool,
    pub l: bool,
    pub g: bool,
    pub avl: bool,
}

/// x86 descriptor table register (`GDTR` or `IDTR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DescriptorTable {
    pub base: u64,
    pub limit: u16,
}

/// x86-64 system, control, and segment registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpecialRegs {
    pub cs: SegmentReg,
    pub ds: SegmentReg,
    pub es: SegmentReg,
    pub fs: SegmentReg,
    pub gs: SegmentReg,
    pub ss: SegmentReg,
    pub tr: SegmentReg,
    pub ldt: SegmentReg,
    pub gdt: DescriptorTable,
    pub idt: DescriptorTable,
    pub cr0: u64,
    pub cr2: u64,
    pub cr3: u64,
    pub cr4: u64,
    pub cr8: u64,
    pub efer: u64,
}

const CR0_PE: u64 = 1 << 0;
const CR0_NW: u64 = 1 << 29;
const CR0_CD: u64 = 1 << 30;
const CR0_PG: u64 = 1 << 31;

const CR4_PAE: u64 = 1 << 5;
const CR4_KNOWN_BITS: u64 = (1 << 0)
    | (1 << 1)
    | (1 << 2)
    | (1 << 3)
    | (1 << 4)
    | (1 << 5)
    | (1 << 6)
    | (1 << 7)
    | (1 << 8)
    | (1 << 9)
    | (1 << 10)
    | (1 << 11)
    | (1 << 12)
    | (1 << 13)
    | (1 << 14)
    | (1 << 16)
    | (1 << 17)
    | (1 << 18)
    | (1 << 20)
    | (1 << 21)
    | (1 << 22)
    | (1 << 23)
    | (1 << 24);

const CR3_RESERVED_UPPER_MASK: u64 = !((1_u64 << 52) - 1);

const EFER_LME: u64 = 1 << 8;
const EFER_LMA: u64 = 1 << 10;

/// Pure pre-flight check matching the four Linux `KVM_SET_SREGS` validation rules.
pub fn check_sregs_kernel_rules(sregs: &SpecialRegs) -> Result<(), &'static str> {
    if (sregs.cr0 >> 32) != 0 {
        return Err("KVM_SET_SREGS rule 3: CR0 bits 63..32 must be 0");
    }
    if (sregs.cr0 & CR0_PG) != 0 && (sregs.cr0 & CR0_PE) == 0 {
        return Err("KVM_SET_SREGS rule 3: CR0.PG requires CR0.PE");
    }
    if (sregs.cr0 & CR0_NW) != 0 && (sregs.cr0 & CR0_CD) == 0 {
        return Err("KVM_SET_SREGS rule 3: CR0.NW requires CR0.CD");
    }
    if (sregs.cr4 & !CR4_KNOWN_BITS) != 0 {
        return Err("KVM_SET_SREGS rule 4: CR4 contains unsupported bits");
    }

    let long_mode_paging = (sregs.efer & EFER_LME) != 0 && (sregs.cr0 & CR0_PG) != 0;
    if long_mode_paging {
        if (sregs.cr4 & CR4_PAE) == 0 {
            return Err("KVM_SET_SREGS rule 1: EFER.LME && CR0.PG requires CR4.PAE");
        }
        if (sregs.efer & EFER_LMA) == 0 {
            return Err("KVM_SET_SREGS rule 1: EFER.LME && CR0.PG requires EFER.LMA");
        }
        if (sregs.cr3 & CR3_RESERVED_UPPER_MASK) != 0 {
            return Err("KVM_SET_SREGS rule 1: CR3 contains reserved physical address bits");
        }
    } else {
        if (sregs.efer & EFER_LMA) != 0 {
            return Err("KVM_SET_SREGS rule 2: EFER.LMA must be 0 outside 64-bit paging");
        }
        if sregs.cs.l {
            return Err("KVM_SET_SREGS rule 2: CS.L must be 0 outside 64-bit paging");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_long_mode_fixture() -> SpecialRegs {
        SpecialRegs {
            cr0: 0x6000_0010 | CR0_PE | CR0_PG,
            cr3: 0x1000,
            cr4: CR4_PAE,
            efer: EFER_LME | EFER_LMA,
            cs: SegmentReg {
                l: true,
                ..SegmentReg::default()
            },
            ..SpecialRegs::default()
        }
    }

    #[test]
    fn check_sregs_kernel_rules_accepts_real_and_long_mode() {
        let real_mode = SpecialRegs {
            cr0: 0x6000_0010,
            ..SpecialRegs::default()
        };
        assert_eq!(check_sregs_kernel_rules(&real_mode), Ok(()));
        assert_eq!(check_sregs_kernel_rules(&valid_long_mode_fixture()), Ok(()));
    }

    #[test]
    fn check_sregs_kernel_rules_rejects_violations_by_rule() {
        let mut missing_pae = valid_long_mode_fixture();
        missing_pae.cr4 = 0;
        assert!(check_sregs_kernel_rules(&missing_pae)
            .unwrap_err()
            .contains("rule 1"));

        let mut bad_cr3 = valid_long_mode_fixture();
        bad_cr3.cr3 = 1 << 52;
        assert!(check_sregs_kernel_rules(&bad_cr3)
            .unwrap_err()
            .contains("rule 1"));

        let cs_l_no_paging = SpecialRegs {
            cs: SegmentReg {
                l: true,
                ..SegmentReg::default()
            },
            ..SpecialRegs::default()
        };
        assert!(check_sregs_kernel_rules(&cs_l_no_paging)
            .unwrap_err()
            .contains("rule 2"));

        let pg_no_pe = SpecialRegs {
            cr0: CR0_PG,
            ..SpecialRegs::default()
        };
        assert!(check_sregs_kernel_rules(&pg_no_pe)
            .unwrap_err()
            .contains("rule 3"));

        let nw_no_cd = SpecialRegs {
            cr0: CR0_NW,
            ..SpecialRegs::default()
        };
        assert!(check_sregs_kernel_rules(&nw_no_cd)
            .unwrap_err()
            .contains("rule 3"));

        let cr0_high = SpecialRegs {
            cr0: 1_u64 << 32,
            ..SpecialRegs::default()
        };
        assert!(check_sregs_kernel_rules(&cr0_high)
            .unwrap_err()
            .contains("rule 3"));

        let bad_cr4 = SpecialRegs {
            cr4: 1_u64 << 15,
            ..SpecialRegs::default()
        };
        assert!(check_sregs_kernel_rules(&bad_cr4)
            .unwrap_err()
            .contains("rule 4"));
    }
}
