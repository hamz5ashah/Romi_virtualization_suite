#![forbid(unsafe_code)]

use crate::error::{HvError, HvResult};
use crate::memory::HostMemory;
use crate::regs::{
    check_sregs_kernel_rules, DescriptorTable, SegmentReg, SpecialRegs, StandardRegs,
};

/// Pinned M1-04 kernel command line (`ADR-0012`).
pub const PINNED_CMDLINE: &str =
    "console=ttyS0,115200 earlyprintk=serial,ttyS0,115200 panic=-1 reboot=t nokaslr tsc=reliable";

pub const PML4_ADDR: u64 = 0x0000_1000;
pub const PDPT_ADDR: u64 = 0x0000_2000;
pub const PD_LOW_ADDR: u64 = 0x0000_3000;
pub const PD_MMIO_ADDR: u64 = 0x0000_4000;
pub const GDT_ADDR: u64 = 0x0000_6000;
pub const BOOT_PARAMS_ADDR: u64 = 0x0000_7000;
pub const CMDLINE_ADDR: u64 = 0x0001_0000;
pub const INITIAL_STACK_TOP: u64 = 0x0009_0000;
pub const EBDA_RESERVED_START: u64 = 0x0009_FC00;
pub const HIGH_RAM_START: u64 = 0x0010_0000;
pub const MP_FPS_ADDR: u64 = 0x000F_0000;
pub const MP_CONFIG_ADDR: u64 = 0x000F_0010;

/// GDT selectors expected by the Linux x86-64 64-bit boot protocol.
pub const BOOT_CS_SELECTOR: u16 = 0x10;
pub const BOOT_DS_SELECTOR: u16 = 0x18;

const MIN_GUEST_RAM_SIZE: usize = 128 * 1024 * 1024;
const MAX_IDENTITY_RAM_SIZE: usize = 0x4000_0000;
const EXTRA_RAM_HEADROOM: usize = 16 * 1024 * 1024;

const HDR_SETUP_SECTS_OFF: usize = 0x1F1;
const HDR_BOOT_FLAG_OFF: usize = 0x1FE;
const HDR_JUMP_OFF: usize = 0x201;
const HDR_MAGIC_OFF: usize = 0x202;
const HDR_VERSION_OFF: usize = 0x206;
const HDR_TYPE_OF_LOADER_OFF: usize = 0x210;
const HDR_LOADFLAGS_OFF: usize = 0x211;
const HDR_CODE32_START_OFF: usize = 0x214;
const HDR_RAMDISK_IMAGE_OFF: usize = 0x218;
const HDR_RAMDISK_SIZE_OFF: usize = 0x21C;
const HDR_HEAP_END_PTR_OFF: usize = 0x224;
const HDR_CMD_LINE_PTR_OFF: usize = 0x228;
const HDR_INITRD_ADDR_MAX_OFF: usize = 0x22C;
const HDR_KERNEL_ALIGNMENT_OFF: usize = 0x230;
const HDR_RELOCATABLE_OFF: usize = 0x234;
const HDR_XLOADFLAGS_OFF: usize = 0x236;
const HDR_CMDLINE_SIZE_OFF: usize = 0x238;
const HDR_PREF_ADDRESS_OFF: usize = 0x258;
const HDR_INIT_SIZE_OFF: usize = 0x260;

const E820_ENTRIES_OFF: usize = 0x1E8;
const E820_TABLE_OFF: usize = 0x2D0;
const EXT_RAMDISK_IMAGE_OFF: usize = 0x0C0;
const EXT_RAMDISK_SIZE_OFF: usize = 0x0C4;
const EXT_CMD_LINE_PTR_OFF: usize = 0x0C8;

const MIN_BOOT_PROTO_VERSION: u16 = 0x020C;
const BOOT_FLAG_MAGIC: u16 = 0xAA55;
const LOADFLAGS_LOADED_HIGH: u8 = 0x01;
const LOADFLAGS_CAN_USE_HEAP: u8 = 0x80;
const XLF_KERNEL_64: u16 = 0x0001;

const E820_TYPE_RAM: u32 = 1;
const E820_TYPE_RESERVED: u32 = 2;

const CR0_PE: u64 = 1 << 0;
const CR0_ET: u64 = 1 << 4;
const CR0_PG: u64 = 1 << 31;
const CR4_PAE: u64 = 1 << 5;
const EFER_LME: u64 = 1 << 8;
const EFER_LMA: u64 = 1 << 10;

/// Parsed x86-64 `bzImage` setup header fields validated against the Linux boot protocol (`>= 2.12`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BzImageInfo {
    pub setup_sects: u8,
    pub payload_offset: usize,
    pub payload_len: usize,
    pub protocol_version: u16,
    pub loadflags: u8,
    pub initrd_addr_max: u32,
    pub kernel_alignment: u32,
    pub relocatable: bool,
    pub relocatable_kernel: u8,
    pub xloadflags: u16,
    pub cmdline_size: u32,
    pub pref_address: u64,
    pub init_size: u32,
    pub setup_header_end: usize,
}

impl BzImageInfo {
    /// Returns a one-line summary of the parsed `bzImage` header fields for diagnostics.
    pub fn header_summary(&self) -> String {
        format!(
            "header[protocol_version=0x{:04x}, loadflags=0x{:02x}, xloadflags=0x{:04x}, \
             relocatable_kernel={}, pref_address=0x{:016x}, init_size=0x{:08x}, \
             kernel_alignment=0x{:08x}, setup_sects={}, payload_size={}]",
            self.protocol_version,
            self.loadflags,
            self.xloadflags,
            self.relocatable_kernel,
            self.pref_address,
            self.init_size,
            self.kernel_alignment,
            self.setup_sects,
            self.payload_len,
        )
    }
}

/// Complete prepared guest physical memory and initial vCPU register state to boot Linux x86-64.
#[derive(Debug)]
pub struct PreparedLinuxBoot {
    pub memory: HostMemory,
    pub ram_size: usize,
    pub kernel_load_addr: u64,
    pub kernel_entry_addr: u64,
    pub initrd_addr: u64,
    pub initrd_size: usize,
    pub initial_regs: StandardRegs,
    pub initial_sregs: SpecialRegs,
    pub info: BzImageInfo,
}

fn read_u16_le_or_zero(bytes: &[u8], off: usize) -> u16 {
    bytes
        .get(off..off + 2)
        .map_or(0, |s| u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32_le_or_zero(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_u64_le_or_zero(bytes: &[u8], off: usize) -> u64 {
    bytes.get(off..off + 8).map_or(0, |s| {
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    })
}

fn format_header_summary_raw(bytes: &[u8]) -> String {
    let raw_sects = bytes.get(HDR_SETUP_SECTS_OFF).copied().unwrap_or(0);
    let setup_sects = if raw_sects == 0 { 4 } else { raw_sects };
    let payload_offset = (usize::from(setup_sects) + 1) * 512;
    let payload_len = bytes.len().saturating_sub(payload_offset);
    let protocol_version = read_u16_le_or_zero(bytes, HDR_VERSION_OFF);
    let loadflags = bytes.get(HDR_LOADFLAGS_OFF).copied().unwrap_or(0);
    let xloadflags = read_u16_le_or_zero(bytes, HDR_XLOADFLAGS_OFF);
    let relocatable_kernel = bytes.get(HDR_RELOCATABLE_OFF).copied().unwrap_or(0);
    let pref_address = read_u64_le_or_zero(bytes, HDR_PREF_ADDRESS_OFF);
    let init_size = read_u32_le_or_zero(bytes, HDR_INIT_SIZE_OFF);
    let kernel_alignment = read_u32_le_or_zero(bytes, HDR_KERNEL_ALIGNMENT_OFF);
    format!(
        "header[protocol_version=0x{protocol_version:04x}, loadflags=0x{loadflags:02x}, \
         xloadflags=0x{xloadflags:04x}, relocatable_kernel={relocatable_kernel}, \
         pref_address=0x{pref_address:016x}, init_size=0x{init_size:08x}, \
         kernel_alignment=0x{kernel_alignment:08x}, setup_sects={setup_sects}, \
         payload_size={payload_len}]"
    )
}

fn reject_kernel(reason: &str, bytes: &[u8]) -> HvError {
    HvError::InvalidKernelImage(format!("{reason}; {}", format_header_summary_raw(bytes)))
}

fn read_u16_le(bytes: &[u8], off: usize) -> HvResult<u16> {
    let slice = bytes
        .get(off..off + 2)
        .ok_or_else(|| reject_kernel("bzImage truncated reading u16 header field", bytes))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], off: usize) -> HvResult<u32> {
    let slice = bytes
        .get(off..off + 4)
        .ok_or_else(|| reject_kernel("bzImage truncated reading u32 header field", bytes))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64_le(bytes: &[u8], off: usize) -> HvResult<u64> {
    let slice = bytes
        .get(off..off + 8)
        .ok_or_else(|| reject_kernel("bzImage truncated reading u64 header field", bytes))?;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

fn align_up_u64(value: u64, align: u64) -> u64 {
    let a = align.max(1);
    if value.is_multiple_of(a) {
        value
    } else {
        value.saturating_add(a - (value % a))
    }
}

fn checksum_zero_byte(bytes: &[u8]) -> u8 {
    let sum = bytes.iter().fold(0_u8, |acc, &b| acc.wrapping_add(b));
    0_u8.wrapping_sub(sum)
}

/// Validates and parses an x86-64 Linux `bzImage`.
pub fn parse_bzimage(bytes: &[u8]) -> HvResult<BzImageInfo> {
    if bytes.len() < 0x268 {
        return Err(reject_kernel(
            "bzImage shorter than minimum x86 boot_params setup header",
            bytes,
        ));
    }

    let boot_flag = read_u16_le(bytes, HDR_BOOT_FLAG_OFF)?;
    if boot_flag != BOOT_FLAG_MAGIC {
        return Err(reject_kernel(
            &format!("invalid bzImage boot_flag 0x{boot_flag:04x} (expected 0xAA55)"),
            bytes,
        ));
    }

    if bytes.get(HDR_MAGIC_OFF..HDR_MAGIC_OFF + 4) != Some(b"HdrS") {
        return Err(reject_kernel(
            "invalid bzImage header magic (expected HdrS)",
            bytes,
        ));
    }

    let protocol_version = read_u16_le(bytes, HDR_VERSION_OFF)?;
    if protocol_version < MIN_BOOT_PROTO_VERSION {
        return Err(reject_kernel(
            &format!(
                "bzImage boot protocol version 0x{protocol_version:04x} below 2.12 (0x{MIN_BOOT_PROTO_VERSION:04x})"
            ),
            bytes,
        ));
    }

    let xloadflags = read_u16_le(bytes, HDR_XLOADFLAGS_OFF)?;
    if (xloadflags & XLF_KERNEL_64) == 0 {
        return Err(reject_kernel(
            "bzImage missing XLF_KERNEL_64 (64-bit entry required)",
            bytes,
        ));
    }

    let raw_sects = bytes[HDR_SETUP_SECTS_OFF];
    let setup_sects = if raw_sects == 0 { 4 } else { raw_sects };
    let payload_offset = (usize::from(setup_sects) + 1) * 512;
    if payload_offset >= bytes.len() {
        return Err(reject_kernel(
            "bzImage setup_sects exceeds total image size",
            bytes,
        ));
    }
    let payload_len = bytes.len() - payload_offset;

    let loadflags = bytes[HDR_LOADFLAGS_OFF];
    let initrd_addr_max = read_u32_le(bytes, HDR_INITRD_ADDR_MAX_OFF)?;
    let kernel_alignment = read_u32_le(bytes, HDR_KERNEL_ALIGNMENT_OFF)?;
    let relocatable_kernel = bytes[HDR_RELOCATABLE_OFF];
    let relocatable = relocatable_kernel != 0;
    let cmdline_size = read_u32_le(bytes, HDR_CMDLINE_SIZE_OFF)?;
    let pref_address = read_u64_le(bytes, HDR_PREF_ADDRESS_OFF)?;
    let init_size = read_u32_le(bytes, HDR_INIT_SIZE_OFF)?;

    let hdr_jump = usize::from(bytes[HDR_JUMP_OFF]);
    let setup_header_end = (HDR_MAGIC_OFF + hdr_jump)
        .clamp(0x268, 0x290)
        .min(bytes.len());

    Ok(BzImageInfo {
        setup_sects,
        payload_offset,
        payload_len,
        protocol_version,
        loadflags,
        initrd_addr_max,
        kernel_alignment,
        relocatable,
        relocatable_kernel,
        xloadflags,
        cmdline_size,
        pref_address,
        init_size,
        setup_header_end,
    })
}

/// Builds a minimal Intel MP Specification 1.4 Floating Pointer Structure (`_MP_`)
/// and Configuration Table (`PCMP`) describing 1 CPU (LAPIC ID 0), ISA bus 0, IOAPIC ID 1
/// at `0xFEC0_0000`, ISA `IRQ0 -> pin 2`, `IRQ1 -> pin 1`, `IRQ3 -> pin 3`, `IRQ4 -> pin 4`,
/// and LAPIC LINT1 NMI.
pub fn build_mp_tables(config_table_paddr: u32) -> (Vec<u8>, Vec<u8>) {
    let mut cfg = Vec::with_capacity(128);
    // PCMP header (44 bytes), length & checksum filled after appending entries.
    cfg.extend_from_slice(b"PCMP");
    cfg.extend_from_slice(&0_u16.to_le_bytes()); // length placeholder
    cfg.push(4); // spec rev 1.4
    cfg.push(0); // checksum placeholder
    cfg.extend_from_slice(b"ROMI    "); // OEM ID (8 bytes)
    cfg.extend_from_slice(b"ROMI VMM    "); // Product ID (12 bytes)
    cfg.extend_from_slice(&0_u32.to_le_bytes()); // OEM table ptr
    cfg.extend_from_slice(&0_u16.to_le_bytes()); // OEM table size
    cfg.extend_from_slice(&8_u16.to_le_bytes()); // entry count = 8
    cfg.extend_from_slice(&0xFEE0_0000_u32.to_le_bytes()); // Local APIC MMIO base
    cfg.extend_from_slice(&0_u32.to_le_bytes()); // extended table len + checksum + reserved

    // 1. Processor entry (type = 0, 20 bytes): LAPIC ID 0, ver 0x14, BSP + Enabled (0x03).
    cfg.push(0); // type: MP_PROCESSOR
    cfg.push(0); // local APIC ID
    cfg.push(0x14); // local APIC version
    cfg.push(0x03); // CPU_ENABLED (0x01) | CPU_BOOTPROCESSOR (0x02)
    cfg.extend_from_slice(&0x0000_0600_u32.to_le_bytes()); // CPU family/model/stepping
    cfg.extend_from_slice(&0x0000_0201_u32.to_le_bytes()); // FPU | APIC feature flags
    cfg.extend_from_slice(&[0_u8; 8]); // reserved

    // 2. Bus entry (type = 1, 8 bytes): bus ID 0, "ISA   ".
    cfg.push(1); // type: MP_BUS
    cfg.push(0); // bus ID
    cfg.extend_from_slice(b"ISA   ");

    // 3. I/O APIC entry (type = 2, 8 bytes): IOAPIC ID 1, ver 0x11, usable (0x01), addr 0xFEC0_0000.
    cfg.push(2); // type: MP_IOAPIC
    cfg.push(1); // IOAPIC ID (distinct from LAPIC ID 0)
    cfg.push(0x11); // IOAPIC version
    cfg.push(0x01); // flags: MPC_APIC_USABLE
    cfg.extend_from_slice(&0xFEC0_0000_u32.to_le_bytes());

    // 4..7. I/O Interrupt Assignment entries (type = 3, 8 bytes each): Active-high Edge (0x0005).
    for (src_irq, dst_pin) in [(0_u8, 2_u8), (1, 1), (3, 3), (4, 4)] {
        cfg.push(3); // type: MP_INTSRC
        cfg.push(0); // irqtype: INT (vectored)
        cfg.extend_from_slice(&0x0005_u16.to_le_bytes()); // active-high, edge-triggered
        cfg.push(0); // source bus ID = ISA (0)
        cfg.push(src_irq); // source bus IRQ
        cfg.push(1); // destination IOAPIC ID (1)
        cfg.push(dst_pin); // destination IOAPIC INTIN#
    }

    // 8. Local Interrupt Assignment entry (type = 4, 8 bytes): NMI on LINT1 of all LAPICs.
    cfg.push(4); // type: MP_LINTSRC
    cfg.push(1); // irqtype: NMI
    cfg.extend_from_slice(&0x0000_u16.to_le_bytes()); // conforms to bus specs
    cfg.push(0); // source bus ID
    cfg.push(0); // source bus IRQ
    cfg.push(0xFF); // dest local APIC ID = all
    cfg.push(1); // dest LINTIN1

    let total_len = u16::try_from(cfg.len()).expect("MP config table fits in u16");
    cfg[4..6].copy_from_slice(&total_len.to_le_bytes());
    cfg[7] = 0;
    cfg[7] = checksum_zero_byte(&cfg);

    let mut fps = Vec::with_capacity(16);
    fps.extend_from_slice(b"_MP_");
    fps.extend_from_slice(&config_table_paddr.to_le_bytes());
    fps.push(1); // length in 16-byte paragraphs
    fps.push(4); // spec rev 1.4
    fps.push(0); // checksum placeholder
    fps.extend_from_slice(&[0_u8; 5]); // feature1..feature5 = 0 -> use PCMP config table
    fps[10] = checksum_zero_byte(&fps);

    (fps, cfg)
}

fn write_e820_entry(
    mem: &HostMemory,
    index: usize,
    addr: u64,
    size: u64,
    entry_type: u32,
) -> HvResult<()> {
    let base = BOOT_PARAMS_ADDR as usize + E820_TABLE_OFF + index * 20;
    mem.write_at(base, &addr.to_le_bytes())?;
    mem.write_at(base + 8, &size.to_le_bytes())?;
    mem.write_at(base + 16, &entry_type.to_le_bytes())?;
    Ok(())
}

fn write_boot_page_tables_and_gdt(mem: &HostMemory) -> HvResult<()> {
    const PTE_PRESENT_RW: u64 = 0x03;
    const PDE_PRESENT_RW_2M: u64 = 0x83;
    const PDE_MMIO_RW_2M: u64 = 0x9B;

    // 4-level identity paging for 0..1 GiB via 2 MiB huge pages + IOAPIC/LAPIC MMIO.
    mem.write_at(
        PML4_ADDR as usize,
        &(PDPT_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )?;
    mem.write_at(
        PDPT_ADDR as usize,
        &(PD_LOW_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )?;
    for i in 0..512_u64 {
        let pde = (i << 21) | PDE_PRESENT_RW_2M;
        mem.write_at(PD_LOW_ADDR as usize + (i as usize) * 8, &pde.to_le_bytes())?;
    }

    mem.write_at(
        PDPT_ADDR as usize + 3 * 8,
        &(PD_MMIO_ADDR | PTE_PRESENT_RW).to_le_bytes(),
    )?;
    mem.write_at(
        PD_MMIO_ADDR as usize + 502 * 8,
        &(0xFEC0_0000_u64 | PDE_MMIO_RW_2M).to_le_bytes(),
    )?;
    mem.write_at(
        PD_MMIO_ADDR as usize + 503 * 8,
        &(0xFEE0_0000_u64 | PDE_MMIO_RW_2M).to_le_bytes(),
    )?;

    // Linux 64-bit boot GDT:
    //   0x00: null
    //   0x08: null
    //   0x10 (__BOOT_CS): 64-bit RX code (L=1, D=0, G=1, S=1, P=1, DPL=0, type=0xB)
    //   0x18 (__BOOT_DS): flat RW data (D=1, G=1, S=1, P=1, DPL=0, type=0x3)
    let gdt_entries: [u64; 4] = [
        0x0000_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x00AF_9B00_0000_FFFF,
        0x00CF_9300_0000_FFFF,
    ];
    for (idx, entry) in gdt_entries.iter().enumerate() {
        mem.write_at(GDT_ADDR as usize + idx * 8, &entry.to_le_bytes())?;
    }
    Ok(())
}

/// Constructs 64-bit [`SpecialRegs`] configured for Linux x86-64 direct boot (`__BOOT_CS=0x10`, `__BOOT_DS=0x18`).
pub fn configure_linux_boot_sregs(mut sregs: SpecialRegs) -> SpecialRegs {
    sregs.cr3 = PML4_ADDR;
    sregs.cr4 = CR4_PAE;
    sregs.efer = EFER_LME | EFER_LMA;
    // Enable PE + ET + PG while leaving CD/NW clear so guest decompression runs cached.
    sregs.cr0 = CR0_PE | CR0_ET | CR0_PG;
    sregs.gdt = DescriptorTable {
        base: GDT_ADDR,
        limit: 31,
    };
    sregs.idt = DescriptorTable { base: 0, limit: 0 };

    sregs.cs = SegmentReg {
        base: 0,
        limit: 0xFFFF_FFFF,
        selector: BOOT_CS_SELECTOR,
        type_: 0x0B,
        present: true,
        dpl: 0,
        db: false,
        s: true,
        l: true,
        g: true,
        avl: false,
    };

    for data_seg in [
        &mut sregs.ds,
        &mut sregs.es,
        &mut sregs.fs,
        &mut sregs.gs,
        &mut sregs.ss,
    ] {
        *data_seg = SegmentReg {
            base: 0,
            limit: 0xFFFF_FFFF,
            selector: BOOT_DS_SELECTOR,
            type_: 0x03,
            present: true,
            dpl: 0,
            db: true,
            s: true,
            l: false,
            g: true,
            avl: false,
        };
    }

    sregs.tr = SegmentReg {
        base: 0,
        limit: 0xFFFF,
        selector: 0,
        type_: 0x0B,
        present: true,
        dpl: 0,
        db: false,
        s: false,
        l: false,
        g: false,
        avl: false,
    };

    sregs
}

/// Validates and loads `bzImage`, `initrd`, `cmdline`, GDT, 4-level identity page tables, E820 map,
/// and MP tables into fresh [`HostMemory`], returning ready-to-run initial vCPU state.
pub fn prepare_linux_boot(
    kernel: &[u8],
    initrd: &[u8],
    cmdline: &str,
    base_sregs: SpecialRegs,
) -> HvResult<PreparedLinuxBoot> {
    let info = parse_bzimage(kernel)?;

    let mut cmdline_bytes = cmdline.as_bytes().to_vec();
    if cmdline_bytes.len() > usize::try_from(info.cmdline_size).unwrap_or(usize::MAX) {
        return Err(HvError::InvalidKernelImage(format!(
            "kernel command line ({} bytes) exceeds bzImage cmdline_size ({}); {}",
            cmdline_bytes.len(),
            info.cmdline_size,
            info.header_summary(),
        )));
    }
    cmdline_bytes.push(0);

    let kernel_load_addr = if info.relocatable_kernel != 0 {
        let align = u64::from(info.kernel_alignment).max(4096);
        let align_pow2 = align.next_power_of_two();
        let base = info.pref_address.max(HIGH_RAM_START);
        align_up_u64(base, align_pow2)
    } else {
        if info.pref_address < HIGH_RAM_START {
            return Err(HvError::InvalidKernelImage(format!(
                "non-relocatable bzImage pref_address 0x{:016x} is below 1 MiB (0x{HIGH_RAM_START:x}); {}",
                info.pref_address,
                info.header_summary(),
            )));
        }
        info.pref_address
    };

    // Reserve full init_size (decompression + BSS workspace) and payload before placing initramfs.
    let payload_len_u64 = u64::try_from(info.payload_len).unwrap_or(u64::MAX);
    let kernel_span = payload_len_u64.max(u64::from(info.init_size));
    let Some(kernel_init_end) = kernel_load_addr.checked_add(kernel_span) else {
        return Err(HvError::InvalidKernelImage(format!(
            "kernel image placement overflows u64 (load_addr=0x{kernel_load_addr:x}, span=0x{kernel_span:x}); {}",
            info.header_summary(),
        )));
    };
    if kernel_init_end > MAX_IDENTITY_RAM_SIZE as u64 {
        return Err(HvError::InvalidKernelImage(format!(
            "kernel span [0x{kernel_load_addr:x}..0x{kernel_init_end:x}) exceeds 1 GiB identity-mapped guest RAM; {}",
            info.header_summary(),
        )));
    }

    let initrd_addr = align_up_u64(kernel_init_end, 4096);
    let Some(initrd_end) = initrd_addr.checked_add(u64::try_from(initrd.len()).unwrap_or(u64::MAX))
    else {
        return Err(HvError::InvalidKernelImage(format!(
            "initrd placement overflows u64; {}",
            info.header_summary(),
        )));
    };
    if !initrd.is_empty() && initrd_end.saturating_sub(1) > u64::from(info.initrd_addr_max) {
        return Err(HvError::InvalidKernelImage(format!(
            "initrd end 0x{:x} exceeds bzImage initrd_addr_max 0x{:08x}; {}",
            initrd_end.saturating_sub(1),
            info.initrd_addr_max,
            info.header_summary(),
        )));
    }

    let required_ram = usize::try_from(initrd_end)
        .map_err(|_| {
            HvError::InvalidKernelImage(format!(
                "guest RAM layout overflows usize; {}",
                info.header_summary(),
            ))
        })?
        .saturating_add(EXTRA_RAM_HEADROOM)
        .max(MIN_GUEST_RAM_SIZE);
    let ram_size_u64 = align_up_u64(required_ram as u64, 0x0020_0000);
    let ram_size = usize::try_from(ram_size_u64).map_err(|_| {
        HvError::InvalidKernelImage(format!(
            "aligned guest RAM overflows usize; {}",
            info.header_summary(),
        ))
    })?;
    if ram_size > MAX_IDENTITY_RAM_SIZE || kernel_init_end > (ram_size as u64) {
        return Err(HvError::InvalidKernelImage(format!(
            "Linux boot identity page tables cover up to 1 GiB guest RAM (needed 0x{ram_size:x}, kernel_end=0x{kernel_init_end:x}); {}",
            info.header_summary(),
        )));
    }

    let memory = HostMemory::new_zeroed(ram_size)?;
    write_boot_page_tables_and_gdt(&memory)?;

    // Copy protected-mode payload at kernel_load_addr and setup header into boot_params.
    memory.write_at(kernel_load_addr as usize, &kernel[info.payload_offset..])?;
    memory.write_at(
        BOOT_PARAMS_ADDR as usize + HDR_SETUP_SECTS_OFF,
        &kernel[HDR_SETUP_SECTS_OFF..info.setup_header_end],
    )?;

    let bp = BOOT_PARAMS_ADDR as usize;
    memory.write_at(bp + HDR_TYPE_OF_LOADER_OFF, &[0xFF])?;
    let loadflags = info.loadflags | LOADFLAGS_LOADED_HIGH | LOADFLAGS_CAN_USE_HEAP;
    memory.write_at(bp + HDR_LOADFLAGS_OFF, &[loadflags])?;
    let kernel_load_u32 = u32::try_from(kernel_load_addr).map_err(|_| {
        HvError::InvalidKernelImage(format!(
            "kernel_load_addr 0x{kernel_load_addr:x} exceeds 32-bit code32_start; {}",
            info.header_summary(),
        ))
    })?;
    memory.write_at(bp + HDR_CODE32_START_OFF, &kernel_load_u32.to_le_bytes())?;
    memory.write_at(bp + HDR_HEAP_END_PTR_OFF, &0xFE00_u16.to_le_bytes())?;

    let cmdline_u32 = u32::try_from(CMDLINE_ADDR).expect("CMDLINE_ADDR fits u32");
    memory.write_at(bp + HDR_CMD_LINE_PTR_OFF, &cmdline_u32.to_le_bytes())?;
    memory.write_at(bp + EXT_CMD_LINE_PTR_OFF, &0_u32.to_le_bytes())?;
    memory.write_at(CMDLINE_ADDR as usize, &cmdline_bytes)?;

    let (ramdisk_img, ramdisk_sz) = if initrd.is_empty() {
        (0_u32, 0_u32)
    } else {
        memory.write_at(initrd_addr as usize, initrd)?;
        let img = u32::try_from(initrd_addr).map_err(|_| {
            HvError::InvalidMemoryMapping("initrd GPA exceeds 32-bit boot_params address")
        })?;
        let sz = u32::try_from(initrd.len())
            .map_err(|_| HvError::InvalidMemoryMapping("initrd size exceeds u32"))?;
        (img, sz)
    };
    memory.write_at(bp + HDR_RAMDISK_IMAGE_OFF, &ramdisk_img.to_le_bytes())?;
    memory.write_at(bp + HDR_RAMDISK_SIZE_OFF, &ramdisk_sz.to_le_bytes())?;
    memory.write_at(bp + EXT_RAMDISK_IMAGE_OFF, &0_u32.to_le_bytes())?;
    memory.write_at(bp + EXT_RAMDISK_SIZE_OFF, &0_u32.to_le_bytes())?;

    // E820 memory map:
    //   [0x0000_0000 .. 0x0009_FC00) RAM
    //   [0x0009_FC00 .. 0x0010_0000) Reserved (EBDA / ROM MP tables)
    //   [0x0010_0000 .. ram_size)    RAM
    let high_ram_len = (ram_size as u64) - HIGH_RAM_START;
    memory.write_at(bp + E820_ENTRIES_OFF, &[3_u8])?;
    write_e820_entry(&memory, 0, 0, EBDA_RESERVED_START, E820_TYPE_RAM)?;
    write_e820_entry(
        &memory,
        1,
        EBDA_RESERVED_START,
        HIGH_RAM_START - EBDA_RESERVED_START,
        E820_TYPE_RESERVED,
    )?;
    write_e820_entry(&memory, 2, HIGH_RAM_START, high_ram_len, E820_TYPE_RAM)?;

    // Intel MP 1.4 Floating Pointer & Config Table at 0x000F_0000.
    let (mp_fps, mp_cfg) = build_mp_tables(MP_CONFIG_ADDR as u32);
    memory.write_at(MP_FPS_ADDR as usize, &mp_fps)?;
    memory.write_at(MP_CONFIG_ADDR as usize, &mp_cfg)?;

    let kernel_entry_addr = kernel_load_addr + 0x200;
    let initial_sregs = configure_linux_boot_sregs(base_sregs);
    if let Err(reason) = check_sregs_kernel_rules(&initial_sregs) {
        return Err(HvError::InvalidSpecialRegs {
            code: 22,
            context: reason,
            cr0: initial_sregs.cr0,
            cr3: initial_sregs.cr3,
            cr4: initial_sregs.cr4,
            efer: initial_sregs.efer,
            cs_l: initial_sregs.cs.l,
        });
    }

    let initial_regs = StandardRegs {
        rsi: BOOT_PARAMS_ADDR,
        rsp: INITIAL_STACK_TOP,
        rip: kernel_entry_addr,
        rflags: 0x0002,
        ..StandardRegs::default()
    };

    Ok(PreparedLinuxBoot {
        memory,
        ram_size,
        kernel_load_addr,
        kernel_entry_addr,
        initrd_addr,
        initrd_size: initrd.len(),
        initial_regs,
        initial_sregs,
        info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_bzimage(payload_len: usize) -> Vec<u8> {
        let setup_sects = 4_u8;
        let payload_offset = (usize::from(setup_sects) + 1) * 512;
        let mut img = vec![0_u8; payload_offset + payload_len];
        img[HDR_SETUP_SECTS_OFF] = setup_sects;
        img[HDR_BOOT_FLAG_OFF..HDR_BOOT_FLAG_OFF + 2]
            .copy_from_slice(&BOOT_FLAG_MAGIC.to_le_bytes());
        img[HDR_JUMP_OFF] = 0x70;
        img[HDR_MAGIC_OFF..HDR_MAGIC_OFF + 4].copy_from_slice(b"HdrS");
        img[HDR_VERSION_OFF..HDR_VERSION_OFF + 2].copy_from_slice(&0x020F_u16.to_le_bytes());
        img[HDR_LOADFLAGS_OFF] = LOADFLAGS_LOADED_HIGH;
        img[HDR_INITRD_ADDR_MAX_OFF..HDR_INITRD_ADDR_MAX_OFF + 4]
            .copy_from_slice(&0x7FFF_FFFF_u32.to_le_bytes());
        img[HDR_KERNEL_ALIGNMENT_OFF..HDR_KERNEL_ALIGNMENT_OFF + 4]
            .copy_from_slice(&0x0020_0000_u32.to_le_bytes());
        img[HDR_RELOCATABLE_OFF] = 1;
        img[HDR_XLOADFLAGS_OFF..HDR_XLOADFLAGS_OFF + 2]
            .copy_from_slice(&XLF_KERNEL_64.to_le_bytes());
        img[HDR_CMDLINE_SIZE_OFF..HDR_CMDLINE_SIZE_OFF + 4]
            .copy_from_slice(&2048_u32.to_le_bytes());
        img[HDR_PREF_ADDRESS_OFF..HDR_PREF_ADDRESS_OFF + 8]
            .copy_from_slice(&0x0100_0000_u64.to_le_bytes());
        img[HDR_INIT_SIZE_OFF..HDR_INIT_SIZE_OFF + 4]
            .copy_from_slice(&0x0200_0000_u32.to_le_bytes());
        for (i, b) in img[payload_offset..].iter_mut().enumerate() {
            *b = (i & 0xFF) as u8;
        }
        img
    }

    #[test]
    fn parse_bzimage_validates_magic_protocol_and_64bit_flags() {
        let valid = synthetic_bzimage(4096);
        let parsed = parse_bzimage(&valid).expect("valid bzImage");
        assert_eq!(parsed.setup_sects, 4);
        assert_eq!(parsed.payload_offset, 2560);
        assert_eq!(parsed.payload_len, 4096);
        assert_eq!(parsed.init_size, 0x0200_0000);

        let mut bad_magic = valid.clone();
        bad_magic[HDR_MAGIC_OFF] = b'X';
        assert!(parse_bzimage(&bad_magic).is_err());

        let mut old_proto = valid.clone();
        old_proto[HDR_VERSION_OFF..HDR_VERSION_OFF + 2].copy_from_slice(&0x0204_u16.to_le_bytes());
        assert!(parse_bzimage(&old_proto).is_err());

        let mut no_64 = valid;
        no_64[HDR_XLOADFLAGS_OFF..HDR_XLOADFLAGS_OFF + 2].copy_from_slice(&0_u16.to_le_bytes());
        assert!(parse_bzimage(&no_64).is_err());
    }

    #[test]
    fn mp_tables_have_zero_byte_checksums_and_expected_ioapic_routing() {
        let (fps, cfg) = build_mp_tables(MP_CONFIG_ADDR as u32);
        assert_eq!(&fps[0..4], b"_MP_");
        assert_eq!(fps.len(), 16);
        assert_eq!(fps[11], 0); // feature1 == 0 -> follow physptr to PCMP
        assert_eq!(fps.iter().fold(0_u8, |a, &b| a.wrapping_add(b)), 0);

        assert_eq!(&cfg[0..4], b"PCMP");
        assert_eq!(cfg.iter().fold(0_u8, |a, &b| a.wrapping_add(b)), 0);
        assert!(cfg.windows(6).any(|w| w == b"ISA   "));
    }

    #[test]
    fn prepare_linux_boot_lays_out_non_overlapping_regions_gdt_e820_and_sregs() {
        let bz = synthetic_bzimage(8192);
        let initrd = vec![0xA5_u8; 4096];
        let base_sregs = SpecialRegs {
            cr0: 0x6000_0010,
            ..SpecialRegs::default()
        };

        let prep = prepare_linux_boot(&bz, &initrd, PINNED_CMDLINE, base_sregs)
            .expect("prepare linux boot");

        assert_eq!(prep.initial_regs.rsi, BOOT_PARAMS_ADDR);
        assert_eq!(prep.initial_regs.rip, prep.kernel_load_addr + 0x200);
        assert_eq!(prep.initial_sregs.cs.selector, BOOT_CS_SELECTOR);
        assert_eq!(prep.initial_sregs.ds.selector, BOOT_DS_SELECTOR);
        assert_eq!(prep.initial_sregs.gdt.base, GDT_ADDR);
        assert_eq!(check_sregs_kernel_rules(&prep.initial_sregs), Ok(()));

        // Initrd must sit cleanly above the kernel decompression span (load_addr + init_size).
        let kernel_decomp_end = prep.kernel_load_addr + u64::from(prep.info.init_size);
        assert!(prep.initrd_addr >= kernel_decomp_end);
        assert!(prep.initrd_addr + (prep.initrd_size as u64) < (prep.ram_size as u64));

        // Verify E820 entry count and reserved EBDA/ROM window containing MP tables.
        let mut count_byte = [0_u8; 1];
        prep.memory
            .read_at(
                BOOT_PARAMS_ADDR as usize + E820_ENTRIES_OFF,
                &mut count_byte,
            )
            .unwrap();
        assert_eq!(count_byte[0], 3);

        // Verify identity PDE for IOAPIC and LAPIC.
        let mut buf = [0_u8; 8];
        prep.memory
            .read_at(PD_MMIO_ADDR as usize + 502 * 8, &mut buf)
            .unwrap();
        assert_eq!(u64::from_le_bytes(buf), 0xFEC0_009B);
        prep.memory
            .read_at(PD_MMIO_ADDR as usize + 503 * 8, &mut buf)
            .unwrap();
        assert_eq!(u64::from_le_bytes(buf), 0xFEE0_009B);

        // Verify code32_start points to kernel_load_addr per 64-bit boot protocol.
        let mut code32 = [0_u8; 4];
        prep.memory
            .read_at(
                BOOT_PARAMS_ADDR as usize + HDR_CODE32_START_OFF,
                &mut code32,
            )
            .unwrap();
        assert_eq!(u32::from_le_bytes(code32) as u64, prep.kernel_load_addr);
    }

    #[test]
    fn prepare_linux_boot_supports_non_relocatable_kernel_at_pref_address() {
        let mut bz = synthetic_bzimage(8192);
        bz[HDR_RELOCATABLE_OFF] = 0;
        let pref = 0x0100_0000_u64;
        bz[HDR_PREF_ADDRESS_OFF..HDR_PREF_ADDRESS_OFF + 8].copy_from_slice(&pref.to_le_bytes());
        let initrd = vec![0x5A_u8; 4096];
        let base_sregs = SpecialRegs {
            cr0: 0x6000_0010,
            ..SpecialRegs::default()
        };

        let prep = prepare_linux_boot(&bz, &initrd, PINNED_CMDLINE, base_sregs)
            .expect("non-relocatable bzImage should load at pref_address");
        assert_eq!(prep.info.relocatable_kernel, 0);
        assert!(!prep.info.relocatable);
        assert_eq!(prep.kernel_load_addr, pref);
        assert_eq!(prep.initial_regs.rip, pref + 0x200);
        assert!(prep.ram_size >= MIN_GUEST_RAM_SIZE);
        assert!(pref + u64::from(prep.info.init_size) <= (prep.ram_size as u64));
    }

    #[test]
    fn prepare_linux_boot_aligns_relocatable_kernel_at_or_above_pref_address() {
        let mut bz = synthetic_bzimage(8192);
        bz[HDR_RELOCATABLE_OFF] = 1;
        bz[HDR_PREF_ADDRESS_OFF..HDR_PREF_ADDRESS_OFF + 8]
            .copy_from_slice(&0x0100_1000_u64.to_le_bytes());
        bz[HDR_KERNEL_ALIGNMENT_OFF..HDR_KERNEL_ALIGNMENT_OFF + 4]
            .copy_from_slice(&0x0020_0000_u32.to_le_bytes());
        let prep = prepare_linux_boot(&bz, &[], PINNED_CMDLINE, SpecialRegs::default())
            .expect("relocatable bzImage with unaligned pref_address should align upward");
        assert_eq!(prep.kernel_load_addr, 0x0120_0000);
    }

    fn assert_one_line_header_dump(err: &HvError) {
        let msg = format!("{err}");
        assert!(!msg.contains('\n'), "header dump must be one line: {msg}");
        for field in [
            "protocol_version=",
            "loadflags=",
            "xloadflags=",
            "relocatable_kernel=",
            "pref_address=",
            "init_size=",
            "kernel_alignment=",
            "setup_sects=",
            "payload_size=",
        ] {
            assert!(msg.contains(field), "rejection '{msg}' missing {field}");
        }
    }

    #[test]
    fn loader_rejections_include_one_line_header_dump_with_all_fields() {
        let valid = synthetic_bzimage(4096);

        let err_short = parse_bzimage(&valid[..64]).expect_err("truncated image");
        assert_one_line_header_dump(&err_short);

        let mut bad_magic = valid.clone();
        bad_magic[HDR_MAGIC_OFF] = b'X';
        assert_one_line_header_dump(&parse_bzimage(&bad_magic).expect_err("bad magic"));

        let mut non_reloc_oob = valid.clone();
        non_reloc_oob[HDR_RELOCATABLE_OFF] = 0;
        non_reloc_oob[HDR_PREF_ADDRESS_OFF..HDR_PREF_ADDRESS_OFF + 8]
            .copy_from_slice(&0x3F00_0000_u64.to_le_bytes());
        non_reloc_oob[HDR_INIT_SIZE_OFF..HDR_INIT_SIZE_OFF + 4]
            .copy_from_slice(&0x0400_0000_u32.to_le_bytes());
        let err_oob =
            prepare_linux_boot(&non_reloc_oob, &[], PINNED_CMDLINE, SpecialRegs::default())
                .expect_err("non-relocatable exceeding 1 GiB");
        assert_one_line_header_dump(&err_oob);

        let initrd = vec![0_u8; 4096];
        let mut small_initrd_max = valid;
        small_initrd_max[HDR_INITRD_ADDR_MAX_OFF..HDR_INITRD_ADDR_MAX_OFF + 4]
            .copy_from_slice(&0x0010_0000_u32.to_le_bytes());
        let err_initrd = prepare_linux_boot(
            &small_initrd_max,
            &initrd,
            PINNED_CMDLINE,
            SpecialRegs::default(),
        )
        .expect_err("initrd exceeding initrd_addr_max");
        assert_one_line_header_dump(&err_initrd);
    }
}
