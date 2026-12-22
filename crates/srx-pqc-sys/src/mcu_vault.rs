//! Zero-heap static SRAM `McuStaticVault` for `RP2350` (`G17.4`, `SN-INV-01`, `ADR-0010` §6).

use crate::host_slab::SecretHandle;
use crate::{ct_eq_slices, zeroize_slice};
use core::fmt;
use core::mem::{offset_of, size_of};
use core::ptr;

/// Maximum slot count allowed inside one static `McuStaticVault` instance.
pub const MCU_VAULT_MAX_SLOTS: usize = 4;

/// Fixed byte capacity per vault slot (fits `ML-KEM-768` `2,400 B` dk and `ML-DSA-65` `4,032 B` sk).
pub const MCU_VAULT_SLOT_BYTES: usize = 4096;

/// `G17.4` `RP2350` `CryptoArena` static SRAM budget (`24 KiB`).
pub const MCU_VAULT_SRAM_BUDGET_BYTES: usize = 24 * 1024;

/// Magic tag identifying an initialized `McuStaticVault` (`"SRXM"`).
pub const MCU_VAULT_MAGIC: u32 = 0x5352_584D;

/// Architecture discriminant for ARMv8-M Cortex-M33 (`Thumb-2`) with TrustZone SAU/IDAU + MPU.
pub const MCU_ARCH_CORTEX_M33_THUMB2: u8 = 1;

/// Architecture discriminant for Hazard3 (`RV32IMAC`) with PMP locks (verify-only waiver active).
pub const MCU_ARCH_HAZARD3_RV32IMAC: u8 = 2;

const SLOT_FREE: u8 = 0;
const SLOT_LIVE: u8 = 1;
const SLOT_REVOKED: u8 = 2;

/// Target `RP2350` execution core architecture governing hardware isolation policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum McuArch {
    CortexM33Thumb2 = MCU_ARCH_CORTEX_M33_THUMB2,
    Hazard3Rv32Imac = MCU_ARCH_HAZARD3_RV32IMAC,
}

impl McuArch {
    /// Decodes a raw C-ABI architecture discriminant.
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            MCU_ARCH_CORTEX_M33_THUMB2 => Some(Self::CortexM33Thumb2),
            MCU_ARCH_HAZARD3_RV32IMAC => Some(Self::Hazard3Rv32Imac),
            _ => None,
        }
    }
}

/// Fail-closed error variants returned by [`McuStaticVault`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McuVaultError {
    InvalidArch,
    HardwareIsolationUnlocked,
    Rv32ImacSecretWaiverActive,
    UninitializedVault,
    InvalidSecretLength,
    VaultFull,
    StaleOrRevokedHandle,
    ResidualNonZeroByte(usize),
}

/// Fixed-layout metadata header for one static vault slot (`12 B`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McuSlotMeta {
    pub generation: u32,
    pub task_id: u32,
    pub len: u16,
    pub state: u8,
    pub reserved: u8,
}

impl McuSlotMeta {
    const EMPTY: Self = Self {
        generation: 0,
        task_id: 0,
        len: 0,
        state: SLOT_FREE,
        reserved: 0,
    };
}

/// Zero-heap, fixed `16,448 B` (`<= 24 KiB`) static SRAM vault for `RP2350` targets.
///
/// Enforces ARMv8-M TrustZone/MPU lock verification on Cortex-M33 (`Thumb-2`) and the
/// fail-closed verify-only waiver on Hazard3 (`RV32IMAC`) per `ADR-0010` §6.
#[repr(C)]
pub struct McuStaticVault {
    pub magic: u32,
    pub next_generation: u32,
    pub arch: u8,
    pub hw_locked: u8,
    pub active_slots: u8,
    pub reserved: u8,
    pub meta: [McuSlotMeta; MCU_VAULT_MAX_SLOTS],
    pub pad: u32,
    pub slots: [[u8; MCU_VAULT_SLOT_BYTES]; MCU_VAULT_MAX_SLOTS],
}

const _: () = assert!(size_of::<McuSlotMeta>() == 12);
const _: () = assert!(size_of::<McuStaticVault>() == 16_448);
const _: () = assert!(size_of::<McuStaticVault>() <= MCU_VAULT_SRAM_BUDGET_BYTES);
const _: () = assert!(offset_of!(McuStaticVault, slots) == 64);

impl fmt::Debug for McuStaticVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McuStaticVault([REDACTED])")
    }
}

impl Drop for McuStaticVault {
    fn drop(&mut self) {
        self.zeroize_all();
    }
}

impl McuStaticVault {
    /// Constructs a new static vault, failing closed when hardware isolation is unlocked.
    pub fn new(arch: McuArch, hw_locked: bool) -> Result<Self, McuVaultError> {
        if !hw_locked {
            return Err(McuVaultError::HardwareIsolationUnlocked);
        }
        Ok(Self {
            magic: MCU_VAULT_MAGIC,
            next_generation: 1,
            arch: arch as u8,
            hw_locked: 1,
            active_slots: 0,
            reserved: 0,
            meta: [McuSlotMeta::EMPTY; MCU_VAULT_MAX_SLOTS],
            pad: 0,
            slots: [[0u8; MCU_VAULT_SLOT_BYTES]; MCU_VAULT_MAX_SLOTS],
        })
    }

    /// Initializes a caller-owned static vault in place without heap allocation.
    ///
    /// On validation error, still zeroes `ptr` when non-null so stale bytes never remain.
    ///
    /// # Safety
    /// Callers must pass either null or a valid, aligned, writable `McuStaticVault` pointer.
    #[allow(unsafe_code)]
    pub unsafe fn init_in_place(
        ptr: *mut Self,
        arch: u8,
        hw_locked: bool,
    ) -> Result<(), McuVaultError> {
        if ptr.is_null() || !ptr.is_aligned() {
            return Err(McuVaultError::UninitializedVault);
        }
        // SAFETY: Caller guarantees non-null aligned `ptr` is writable for `size_of::<Self>()`.
        // Use volatile writes so LLVM DSE cannot elide zeroing stale SRAM on early error returns.
        unsafe {
            let base = ptr.cast::<u8>();
            for i in 0..size_of::<Self>() {
                ptr::write_volatile(base.add(i), 0);
            }
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        }
        let Some(parsed_arch) = McuArch::from_u8(arch) else {
            return Err(McuVaultError::InvalidArch);
        };
        if !hw_locked {
            return Err(McuVaultError::HardwareIsolationUnlocked);
        }
        // SAFETY: `ptr` was zeroed above and is valid for writing metadata fields.
        unsafe {
            (*ptr).magic = MCU_VAULT_MAGIC;
            (*ptr).next_generation = 1;
            (*ptr).arch = parsed_arch as u8;
            (*ptr).hw_locked = 1;
        }
        Ok(())
    }

    /// Returns `true` only when initialized, hardware-locked, and on Cortex-M33 (`Thumb-2`).
    pub fn can_hold_secrets(&self) -> bool {
        self.magic == MCU_VAULT_MAGIC
            && self.hw_locked == 1
            && self.arch == MCU_ARCH_CORTEX_M33_THUMB2
    }

    /// Returns the number of live secret slots.
    pub fn live_count(&self) -> usize {
        self.meta.iter().filter(|m| m.state == SLOT_LIVE).count()
    }

    /// Stores `secret` into a free static slot owned by `task_id` and returns an affine handle.
    pub fn alloc_secret(
        &mut self,
        task_id: u32,
        secret: &[u8],
    ) -> Result<SecretHandle, McuVaultError> {
        self.check_secret_access()?;
        if secret.is_empty() || secret.len() > MCU_VAULT_SLOT_BYTES {
            return Err(McuVaultError::InvalidSecretLength);
        }
        let len_u16 =
            u16::try_from(secret.len()).map_err(|_| McuVaultError::InvalidSecretLength)?;
        let Some(idx) = self.meta.iter().position(|m| m.state == SLOT_FREE) else {
            return Err(McuVaultError::VaultFull);
        };
        let idx_u32 = u32::try_from(idx).map_err(|_| McuVaultError::VaultFull)?;
        let prev_gen = self.meta[idx].generation;
        let mut generation = self.bump_generation();
        if generation == prev_gen {
            generation = self.bump_generation();
        }
        zeroize_slice(&mut self.slots[idx]);
        self.slots[idx][..secret.len()].copy_from_slice(secret);
        self.meta[idx] = McuSlotMeta {
            generation,
            task_id,
            len: len_u16,
            state: SLOT_LIVE,
            reserved: 0,
        };
        self.active_slots = self.active_slots.saturating_add(1);
        Ok(SecretHandle::from_parts(idx_u32, generation))
    }

    /// Compares `probe` against the secret referenced by `handle` in constant time.
    pub fn ct_eq_secret(&self, handle: &SecretHandle, probe: &[u8]) -> Result<bool, McuVaultError> {
        self.check_secret_access()?;
        let idx = self.validate_live_handle(handle)?;
        let slot_len = usize::from(self.meta[idx].len);
        if slot_len == 0 || slot_len > MCU_VAULT_SLOT_BYTES {
            return Err(McuVaultError::InvalidSecretLength);
        }
        if probe.len() != slot_len {
            return Ok(false);
        }
        Ok(ct_eq_slices(&self.slots[idx][..slot_len], probe))
    }

    /// Transitions a live slot through `SLOT_REVOKED`, volatile-zeroizes all `4,096 B`,
    /// verifies zero residue, and returns the slot to `SLOT_FREE`.
    pub fn revoke_and_zeroize(&mut self, handle: SecretHandle) -> Result<(), McuVaultError> {
        if self.magic != MCU_VAULT_MAGIC {
            return Err(McuVaultError::UninitializedVault);
        }
        let idx = self.validate_live_handle(&handle)?;
        self.revoke_slot_index(idx)
    }

    /// Revokes and volatile-zeroizes every live or revoked slot owned by `task_id`.
    pub fn reap_task(&mut self, task_id: u32) -> Result<u32, McuVaultError> {
        if self.magic != MCU_VAULT_MAGIC {
            return Err(McuVaultError::UninitializedVault);
        }
        let mut reaped = 0u32;
        let mut first_err: Option<McuVaultError> = None;
        for idx in 0..MCU_VAULT_MAX_SLOTS {
            let owned = matches!(self.meta[idx].state, SLOT_LIVE | SLOT_REVOKED)
                && self.meta[idx].task_id == task_id;
            if owned {
                match self.revoke_slot_index(idx) {
                    Ok(()) => reaped = reaped.saturating_add(1),
                    Err(e) => {
                        if first_err.is_none() {
                            first_err = Some(e);
                        }
                    }
                }
            }
        }
        if let Some(err) = first_err {
            return Err(err);
        }
        Ok(reaped)
    }

    /// Volatile-zeroizes all secret slots and clears vault initialization metadata.
    #[allow(unsafe_code)]
    pub fn zeroize_all(&mut self) {
        const _: () = assert!(!core::mem::needs_drop::<McuSlotMeta>());
        for slot in &mut self.slots {
            zeroize_slice(slot);
        }
        // SAFETY: `self` is uniquely borrowed, `#[repr(C)]`, and contains only trivially droppable scalars/arrays.
        unsafe {
            crate::srx_pqc_zeroize((self as *mut Self).cast::<u8>(), size_of::<Self>());
        }
    }

    fn check_secret_access(&self) -> Result<(), McuVaultError> {
        if self.magic != MCU_VAULT_MAGIC {
            return Err(McuVaultError::UninitializedVault);
        }
        if self.hw_locked != 1 {
            return Err(McuVaultError::HardwareIsolationUnlocked);
        }
        match McuArch::from_u8(self.arch) {
            Some(McuArch::CortexM33Thumb2) => Ok(()),
            Some(McuArch::Hazard3Rv32Imac) => Err(McuVaultError::Rv32ImacSecretWaiverActive),
            None => Err(McuVaultError::InvalidArch),
        }
    }

    fn validate_live_handle(&self, handle: &SecretHandle) -> Result<usize, McuVaultError> {
        let idx = handle.index() as usize;
        let generation = handle.generation();
        if generation == 0 || idx >= MCU_VAULT_MAX_SLOTS {
            return Err(McuVaultError::StaleOrRevokedHandle);
        }
        let meta = &self.meta[idx];
        if meta.state != SLOT_LIVE || meta.generation != generation {
            return Err(McuVaultError::StaleOrRevokedHandle);
        }
        Ok(idx)
    }

    #[allow(unsafe_code)]
    fn revoke_slot_index(&mut self, idx: usize) -> Result<(), McuVaultError> {
        self.meta[idx].state = SLOT_REVOKED;
        zeroize_slice(&mut self.slots[idx]);
        let ptr = self.slots[idx].as_ptr();
        for offset in 0..MCU_VAULT_SLOT_BYTES {
            // SAFETY: `offset < MCU_VAULT_SLOT_BYTES` is within `self.slots[idx]`.
            let byte = unsafe { ptr::read_volatile(ptr.add(offset)) };
            if byte != 0 {
                return Err(McuVaultError::ResidualNonZeroByte(offset));
            }
        }
        self.meta[idx].task_id = 0;
        self.meta[idx].len = 0;
        self.meta[idx].state = SLOT_FREE;
        self.active_slots = self.active_slots.saturating_sub(1);
        Ok(())
    }

    fn bump_generation(&mut self) -> u32 {
        let current = self.next_generation.max(1);
        let next = current.wrapping_add(1);
        self.next_generation = if next == 0 { 1 } else { next };
        current
    }
}
