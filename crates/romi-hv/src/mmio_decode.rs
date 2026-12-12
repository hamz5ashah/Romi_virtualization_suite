#![forbid(unsafe_code)]

use crate::error::{HvError, HvResult};
use crate::regs::StandardRegs;

/// Architectural x86/x86-64 general-purpose register identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpReg {
    Rax,
    Rcx,
    Rdx,
    Rbx,
    Rsp,
    Rbp,
    Rsi,
    Rdi,
    R8,
    R9,
    R10,
    R11,
    R12,
    R13,
    R14,
    R15,
}

impl GpReg {
    fn from_index(idx: u8) -> Option<Self> {
        match idx {
            0 => Some(Self::Rax),
            1 => Some(Self::Rcx),
            2 => Some(Self::Rdx),
            3 => Some(Self::Rbx),
            4 => Some(Self::Rsp),
            5 => Some(Self::Rbp),
            6 => Some(Self::Rsi),
            7 => Some(Self::Rdi),
            8 => Some(Self::R8),
            9 => Some(Self::R9),
            10 => Some(Self::R10),
            11 => Some(Self::R11),
            12 => Some(Self::R12),
            13 => Some(Self::R13),
            14 => Some(Self::R14),
            15 => Some(Self::R15),
            _ => None,
        }
    }

    /// Reads the full 64-bit register value from `regs`.
    pub fn read_u64(self, regs: &StandardRegs) -> u64 {
        match self {
            Self::Rax => regs.rax,
            Self::Rcx => regs.rcx,
            Self::Rdx => regs.rdx,
            Self::Rbx => regs.rbx,
            Self::Rsp => regs.rsp,
            Self::Rbp => regs.rbp,
            Self::Rsi => regs.rsi,
            Self::Rdi => regs.rdi,
            Self::R8 => regs.r8,
            Self::R9 => regs.r9,
            Self::R10 => regs.r10,
            Self::R11 => regs.r11,
            Self::R12 => regs.r12,
            Self::R13 => regs.r13,
            Self::R14 => regs.r14,
            Self::R15 => regs.r15,
        }
    }

    fn slot_mut(self, regs: &mut StandardRegs) -> &mut u64 {
        match self {
            Self::Rax => &mut regs.rax,
            Self::Rcx => &mut regs.rcx,
            Self::Rdx => &mut regs.rdx,
            Self::Rbx => &mut regs.rbx,
            Self::Rsp => &mut regs.rsp,
            Self::Rbp => &mut regs.rbp,
            Self::Rsi => &mut regs.rsi,
            Self::Rdi => &mut regs.rdi,
            Self::R8 => &mut regs.r8,
            Self::R9 => &mut regs.r9,
            Self::R10 => &mut regs.r10,
            Self::R11 => &mut regs.r11,
            Self::R12 => &mut regs.r12,
            Self::R13 => &mut regs.r13,
            Self::R14 => &mut regs.r14,
            Self::R15 => &mut regs.r15,
        }
    }
}

/// Decoded result of an x86/x86-64 `MOV`-form MMIO instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmioDecodedOp {
    Read {
        dest: GpReg,
        high_byte: bool,
        size: u8,
        insn_len: u8,
    },
    Write {
        value: u64,
        size: u8,
        insn_len: u8,
    },
}

/// Applies an MMIO read response of `size` bytes (`1`, `2`, `4`, or `8`) into `regs`.
///
/// Follows x86-64 architectural semantics: `8`/`16`-bit writes preserve upper bits; `32`-bit writes
/// zero-extend into the full `64`-bit register; `64`-bit writes replace the full register.
pub fn apply_mmio_read_to_regs(
    regs: &mut StandardRegs,
    dest: GpReg,
    high_byte: bool,
    size: u8,
    value: u64,
) -> HvResult<()> {
    let slot = dest.slot_mut(regs);
    match size {
        1 if high_byte => {
            *slot = (*slot & !0xFF00) | ((value & 0xFF) << 8);
        }
        1 => {
            *slot = (*slot & !0xFF) | (value & 0xFF);
        }
        2 => {
            *slot = (*slot & !0xFFFF) | (value & 0xFFFF);
        }
        4 => {
            *slot = value & 0xFFFF_FFFF;
        }
        8 => {
            *slot = value;
        }
        _ => {
            return Err(HvError::BackendFailure {
                code: i32::from(size),
                context: "unsupported MMIO width in apply_mmio_read_to_regs",
            });
        }
    }
    Ok(())
}

/// Decodes a limited set of x86/x86-64 `MOV` instruction forms used for MMIO (`ADR-0011`):
/// - `0x88` / `0x89`: `MOV r/m, r` (write widths 1/2/4/8)
/// - `0x8A` / `0x8B`: `MOV r, r/m` (read widths 1/2/4/8)
/// - `0xC6 /0` / `0xC7 /0`: `MOV r/m, imm` (immediate write widths 1/2/4/8)
/// - `0xA0..=0xA3`: `MOV AL/AX/EAX/RAX, moffs` and reverse (widths 1/2/4/8)
pub fn decode_mmio_mov(
    bytes: &[u8],
    cs_l: bool,
    cs_d: bool,
    regs: &StandardRegs,
) -> HvResult<MmioDecodedOp> {
    if bytes.is_empty() {
        return Err(HvError::BackendFailure {
            code: -1,
            context: "empty InstructionBytes in MMIO decoder",
        });
    }

    let mut pos = 0_usize;
    let mut has_66 = false;
    let mut has_67 = false;
    while pos < bytes.len() {
        match bytes[pos] {
            0x66 => {
                has_66 = true;
                pos += 1;
            }
            0x67 => {
                has_67 = true;
                pos += 1;
            }
            0x26 | 0x2E | 0x36 | 0x3E | 0x64 | 0x65 | 0xF0 | 0xF2 | 0xF3 => {
                pos += 1;
            }
            _ => break,
        }
    }

    let mut has_rex = false;
    let mut rex_w = false;
    let mut rex_r = false;
    if cs_l && pos < bytes.len() && (0x40..=0x4F).contains(&bytes[pos]) {
        let rex = bytes[pos];
        has_rex = true;
        rex_w = (rex & 0x08) != 0;
        rex_r = (rex & 0x04) != 0;
        pos += 1;
    }

    let Some(&opcode) = bytes.get(pos) else {
        return Err(HvError::BackendFailure {
            code: -1,
            context: "truncated opcode in MMIO decoder",
        });
    };
    pos += 1;

    let word_size = if cs_l {
        if rex_w {
            8
        } else if has_66 {
            2
        } else {
            4
        }
    } else if cs_d {
        if has_66 {
            2
        } else {
            4
        }
    } else if has_66 {
        4
    } else {
        2
    };

    let addr_bits = if cs_l {
        if has_67 {
            32
        } else {
            64
        }
    } else if cs_d {
        if has_67 {
            16
        } else {
            32
        }
    } else if has_67 {
        32
    } else {
        16
    };

    match opcode {
        // MOV r/m8, r8 | MOV r/m{16,32,64}, r{16,32,64}
        0x88 | 0x89 => {
            let modrm = read_u8(bytes, &mut pos)?;
            ensure_memory_operand(modrm)?;
            skip_modrm_ea(bytes, &mut pos, modrm, addr_bits)?;
            let size = if opcode == 0x88 { 1 } else { word_size };
            let (reg, high_byte) = decode_modrm_reg(modrm, size, has_rex, rex_r)?;
            let raw = reg.read_u64(regs);
            let value = extract_reg_value(raw, size, high_byte);
            let insn_len = u8::try_from(pos).unwrap_or(u8::MAX);
            Ok(MmioDecodedOp::Write {
                value,
                size,
                insn_len,
            })
        }
        // MOV r8, r/m8 | MOV r{16,32,64}, r/m{16,32,64}
        0x8A | 0x8B => {
            let modrm = read_u8(bytes, &mut pos)?;
            ensure_memory_operand(modrm)?;
            skip_modrm_ea(bytes, &mut pos, modrm, addr_bits)?;
            let size = if opcode == 0x8A { 1 } else { word_size };
            let (dest, high_byte) = decode_modrm_reg(modrm, size, has_rex, rex_r)?;
            let insn_len = u8::try_from(pos).unwrap_or(u8::MAX);
            Ok(MmioDecodedOp::Read {
                dest,
                high_byte,
                size,
                insn_len,
            })
        }
        // MOV r/m8, imm8 | MOV r/m{16,32,64}, imm{16,32}
        0xC6 | 0xC7 => {
            let modrm = read_u8(bytes, &mut pos)?;
            ensure_memory_operand(modrm)?;
            if ((modrm >> 3) & 0x07) != 0 {
                return Err(HvError::BackendFailure {
                    code: i32::from(opcode),
                    context: "unsupported C6/C7 ModRM sub-opcode in MMIO decoder",
                });
            }
            skip_modrm_ea(bytes, &mut pos, modrm, addr_bits)?;
            let size = if opcode == 0xC6 { 1 } else { word_size };
            let value = match size {
                1 => u64::from(read_u8(bytes, &mut pos)?),
                2 => u64::from(read_u16(bytes, &mut pos)?),
                4 => u64::from(read_u32(bytes, &mut pos)?),
                8 => {
                    let imm32 = read_u32(bytes, &mut pos)? as i32;
                    i64::from(imm32) as u64
                }
                _ => {
                    return Err(HvError::BackendFailure {
                        code: i32::from(size),
                        context: "invalid immediate width in MMIO decoder",
                    });
                }
            };
            let insn_len = u8::try_from(pos).unwrap_or(u8::MAX);
            Ok(MmioDecodedOp::Write {
                value,
                size,
                insn_len,
            })
        }
        // MOV AL/AX/EAX/RAX, moffs
        0xA0 | 0xA1 => {
            advance_checked(bytes, &mut pos, usize::from(addr_bits / 8))?;
            let size = if opcode == 0xA0 { 1 } else { word_size };
            let insn_len = u8::try_from(pos).unwrap_or(u8::MAX);
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rax,
                high_byte: false,
                size,
                insn_len,
            })
        }
        // MOV moffs, AL/AX/EAX/RAX
        0xA2 | 0xA3 => {
            advance_checked(bytes, &mut pos, usize::from(addr_bits / 8))?;
            let size = if opcode == 0xA2 { 1 } else { word_size };
            let value = extract_reg_value(regs.rax, size, false);
            let insn_len = u8::try_from(pos).unwrap_or(u8::MAX);
            Ok(MmioDecodedOp::Write {
                value,
                size,
                insn_len,
            })
        }
        other => Err(HvError::BackendFailure {
            code: i32::from(other),
            context: "unsupported MMIO opcode in WHP MOV decoder",
        }),
    }
}

fn ensure_memory_operand(modrm: u8) -> HvResult<()> {
    if (modrm >> 6) == 0b11 {
        return Err(HvError::BackendFailure {
            code: i32::from(modrm),
            context: "register-direct ModRM invalid for MMIO exit",
        });
    }
    Ok(())
}

fn decode_modrm_reg(modrm: u8, size: u8, has_rex: bool, rex_r: bool) -> HvResult<(GpReg, bool)> {
    let base_bits = (modrm >> 3) & 0x07;
    if size == 1 && !has_rex && base_bits >= 4 {
        let reg = GpReg::from_index(base_bits - 4).ok_or(HvError::BackendFailure {
            code: i32::from(base_bits),
            context: "invalid high-byte register index in MMIO decoder",
        })?;
        return Ok((reg, true));
    }
    let idx = base_bits | if rex_r { 8 } else { 0 };
    let reg = GpReg::from_index(idx).ok_or(HvError::BackendFailure {
        code: i32::from(idx),
        context: "invalid GP register index in MMIO decoder",
    })?;
    Ok((reg, false))
}

fn extract_reg_value(raw: u64, size: u8, high_byte: bool) -> u64 {
    match size {
        1 if high_byte => (raw >> 8) & 0xFF,
        1 => raw & 0xFF,
        2 => raw & 0xFFFF,
        4 => raw & 0xFFFF_FFFF,
        _ => raw,
    }
}

fn skip_modrm_ea(bytes: &[u8], pos: &mut usize, modrm: u8, addr_bits: u8) -> HvResult<()> {
    let mod_bits = modrm >> 6;
    let rm = modrm & 0x07;
    if addr_bits == 16 {
        let disp_bytes = match mod_bits {
            0 if rm == 6 => 2,
            1 => 1,
            2 => 2,
            _ => 0,
        };
        advance_checked(bytes, pos, disp_bytes)
    } else {
        let mut disp_bytes = match mod_bits {
            1 => 1,
            2 => 4,
            _ => 0,
        };
        if rm == 4 {
            let sib = read_u8(bytes, pos)?;
            if mod_bits == 0 && (sib & 0x07) == 5 {
                disp_bytes = 4;
            }
        } else if mod_bits == 0 && rm == 5 {
            disp_bytes = 4;
        }
        advance_checked(bytes, pos, disp_bytes)
    }
}

fn advance_checked(bytes: &[u8], pos: &mut usize, count: usize) -> HvResult<()> {
    if pos.saturating_add(count) > bytes.len() {
        return Err(HvError::BackendFailure {
            code: -1,
            context: "truncated displacement in MMIO decoder",
        });
    }
    *pos += count;
    Ok(())
}

fn read_u8(bytes: &[u8], pos: &mut usize) -> HvResult<u8> {
    let Some(&val) = bytes.get(*pos) else {
        return Err(HvError::BackendFailure {
            code: -1,
            context: "truncated instruction byte in MMIO decoder",
        });
    };
    *pos += 1;
    Ok(val)
}

fn read_u16(bytes: &[u8], pos: &mut usize) -> HvResult<u16> {
    let b0 = read_u8(bytes, pos)?;
    let b1 = read_u8(bytes, pos)?;
    Ok(u16::from_le_bytes([b0, b1]))
}

fn read_u32(bytes: &[u8], pos: &mut usize) -> HvResult<u32> {
    let b0 = read_u8(bytes, pos)?;
    let b1 = read_u8(bytes, pos)?;
    let b2 = read_u8(bytes, pos)?;
    let b3 = read_u8(bytes, pos)?;
    Ok(u32::from_le_bytes([b0, b1, b2, b3]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_64bit_mov_writes_and_reads_for_widths_1_2_4_8() {
        let regs = StandardRegs {
            rax: 0x0123_4567_89AB_CDEF,
            rcx: 0xDEAD_BEEF_1122_3344,
            r8: 0xCAFE_BABE_9988_7766,
            ..StandardRegs::default()
        };

        // mov byte ptr [rdi], al -> 88 07
        assert_eq!(
            decode_mmio_mov(&[0x88, 0x07], true, false, &regs),
            Ok(MmioDecodedOp::Write {
                value: 0xEF,
                size: 1,
                insn_len: 2,
            })
        );
        // mov word ptr [rdi+2], ax -> 66 89 47 02
        assert_eq!(
            decode_mmio_mov(&[0x66, 0x89, 0x47, 0x02], true, false, &regs),
            Ok(MmioDecodedOp::Write {
                value: 0xCDEF,
                size: 2,
                insn_len: 4,
            })
        );
        // mov dword ptr [rdi+4], ecx -> 89 4F 04
        assert_eq!(
            decode_mmio_mov(&[0x89, 0x4F, 0x04], true, false, &regs),
            Ok(MmioDecodedOp::Write {
                value: 0x1122_3344,
                size: 4,
                insn_len: 3,
            })
        );
        // mov qword ptr [rdi+8], r8 -> 4C 89 47 08 (REX.WR)
        assert_eq!(
            decode_mmio_mov(&[0x4C, 0x89, 0x47, 0x08], true, false, &regs),
            Ok(MmioDecodedOp::Write {
                value: 0xCAFE_BABE_9988_7766,
                size: 8,
                insn_len: 4,
            })
        );

        // Reads into AL, DX, EBX, R8, SPL, AH
        assert_eq!(
            decode_mmio_mov(&[0x8A, 0x07], true, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rax,
                high_byte: false,
                size: 1,
                insn_len: 2,
            })
        );
        assert_eq!(
            decode_mmio_mov(&[0x8A, 0x27], true, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rax,
                high_byte: true,
                size: 1,
                insn_len: 2,
            })
        );
        assert_eq!(
            decode_mmio_mov(&[0x40, 0x8A, 0x27], true, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rsp,
                high_byte: false,
                size: 1,
                insn_len: 3,
            })
        );
        assert_eq!(
            decode_mmio_mov(&[0x66, 0x8B, 0x57, 0x02], true, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rdx,
                high_byte: false,
                size: 2,
                insn_len: 4,
            })
        );
        assert_eq!(
            decode_mmio_mov(&[0x8B, 0x5F, 0x04], true, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rbx,
                high_byte: false,
                size: 4,
                insn_len: 3,
            })
        );
        assert_eq!(
            decode_mmio_mov(&[0x4C, 0x8B, 0x47, 0x08], true, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::R8,
                high_byte: false,
                size: 8,
                insn_len: 4,
            })
        );
    }

    #[test]
    fn decodes_immediate_moffs_and_16bit_real_mode_movs() {
        let regs = StandardRegs {
            rax: 0x5566_7788,
            ..StandardRegs::default()
        };

        // 64-bit mov dword ptr [rsp+0x10], 0xAABBCCDD -> C7 44 24 10 DD CC BB AA (SIB + disp8)
        assert_eq!(
            decode_mmio_mov(
                &[0xC7, 0x44, 0x24, 0x10, 0xDD, 0xCC, 0xBB, 0xAA],
                true,
                false,
                &regs
            ),
            Ok(MmioDecodedOp::Write {
                value: 0xAABB_CCDD,
                size: 4,
                insn_len: 8,
            })
        );
        // 64-bit sign-extended mov qword ptr [rdi], -4 -> 48 C7 07 FC FF FF FF
        assert_eq!(
            decode_mmio_mov(
                &[0x48, 0xC7, 0x07, 0xFC, 0xFF, 0xFF, 0xFF],
                true,
                false,
                &regs
            ),
            Ok(MmioDecodedOp::Write {
                value: (-4_i64) as u64,
                size: 8,
                insn_len: 7,
            })
        );
        // 16-bit real mode: mov byte ptr [bx], ah -> 88 27
        assert_eq!(
            decode_mmio_mov(&[0x88, 0x27], false, false, &regs),
            Ok(MmioDecodedOp::Write {
                value: 0x77,
                size: 1,
                insn_len: 2,
            })
        );
        // 16-bit real mode: mov ax, word ptr [0x9000] -> A1 00 90
        assert_eq!(
            decode_mmio_mov(&[0xA1, 0x00, 0x90], false, false, &regs),
            Ok(MmioDecodedOp::Read {
                dest: GpReg::Rax,
                high_byte: false,
                size: 2,
                insn_len: 3,
            })
        );
        // Unsupported opcode fails closed.
        assert!(decode_mmio_mov(&[0x90], true, false, &regs).is_err());
        assert!(decode_mmio_mov(&[0x88, 0xC0], true, false, &regs).is_err());
    }

    #[test]
    fn apply_mmio_read_to_regs_respects_x86_width_zero_extension_rules() {
        let mut regs = StandardRegs {
            rcx: 0xFFFF_FFFF_1122_3344,
            r8: 0xAAAA_BBBB_CCCC_DDDD,
            ..StandardRegs::default()
        };

        apply_mmio_read_to_regs(&mut regs, GpReg::Rcx, false, 1, 0xAA).unwrap();
        assert_eq!(regs.rcx, 0xFFFF_FFFF_1122_33AA);

        apply_mmio_read_to_regs(&mut regs, GpReg::Rcx, true, 1, 0xBB).unwrap();
        assert_eq!(regs.rcx, 0xFFFF_FFFF_1122_BBAA);

        apply_mmio_read_to_regs(&mut regs, GpReg::Rcx, false, 2, 0xCAFE).unwrap();
        assert_eq!(regs.rcx, 0xFFFF_FFFF_1122_CAFE);

        apply_mmio_read_to_regs(&mut regs, GpReg::Rcx, false, 4, 0x1234_5678).unwrap();
        assert_eq!(regs.rcx, 0x0000_0000_1234_5678);

        apply_mmio_read_to_regs(&mut regs, GpReg::R8, false, 8, 0x0123_4567_89AB_CDEF).unwrap();
        assert_eq!(regs.r8, 0x0123_4567_89AB_CDEF);
    }
}
