//! Runtime ABI v2 foundation.
//!
//! Only the types in this module cross the public boundary. Rust-owned values
//! remain behind validated, runtime-scoped handles.

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

pub const ADESH_RUNTIME_ABI_V2_MAJOR: u16 = 2;
pub const ADESH_RUNTIME_ABI_V2_MINOR: u16 = 0;
pub const ADESH_RUNTIME_ABI_V2_FEATURE_HANDLES: u64 = 1 << 0;
pub const ADESH_RUNTIME_ABI_V2_FEATURE_PANIC_STATUS: u64 = 1 << 1;

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdeshV2Status {
    Ok = 0,
    InvalidArgument = 1,
    InvalidPointer = 2,
    InvalidHandle = 3,
    StaleHandle = 4,
    TypeMismatch = 5,
    Ownership = 6,
    AllocationFailed = 7,
    RuntimeFailure = 8,
    Unsupported = 9,
    Panic = 10,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdeshV2VersionRequest {
    pub size: u32,
    pub major: u16,
    pub minor: u16,
    pub features: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdeshV2VersionResponse {
    pub size: u32,
    pub major: u16,
    pub minor: u16,
    pub features: u64,
    pub status: AdeshV2Status,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdeshV2Value {
    pub kind: u32,
    pub flags: u32,
    pub payload: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdeshV2Bytes {
    pub data: *const u8,
    pub len: u64,
    pub capacity: u64,
    pub encoding: u32,
    pub flags: u32,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdeshV2HandleKind {
    Value = 1,
    String = 2,
    Array = 3,
    Closure = 4,
    Resource = 5,
    StrongRef = 6,
    WeakRef = 7,
}

/// Opaque 64-bit handle. Layout: runtime-id (16), generation (24),
/// slot (20), kind (4). The bit layout is private to this implementation;
/// callers must treat handles as opaque.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct AdeshV2Handle(u64);

impl AdeshV2Handle {
    const KIND_BITS: u64 = 4;
    const SLOT_BITS: u64 = 20;
    const GENERATION_BITS: u64 = 24;
    const KIND_MASK: u64 = (1 << Self::KIND_BITS) - 1;
    const SLOT_MASK: u64 = (1 << Self::SLOT_BITS) - 1;
    const GENERATION_MASK: u64 = (1 << Self::GENERATION_BITS) - 1;

    fn pack(runtime: u16, generation: u32, slot: u32, kind: AdeshV2HandleKind) -> Option<Self> {
        if slot as u64 > Self::SLOT_MASK || generation as u64 > Self::GENERATION_MASK {
            return None;
        }
        Some(Self(
            (runtime as u64) << 48
                | (generation as u64) << 24
                | (slot as u64) << 4
                | kind as u64,
        ))
    }

    fn unpack(self) -> (u16, u32, u32, u8) {
        (
            (self.0 >> 48) as u16,
            ((self.0 >> 24) & Self::GENERATION_MASK) as u32,
            ((self.0 >> 4) & Self::SLOT_MASK) as u32,
            (self.0 & Self::KIND_MASK) as u8,
        )
    }

    pub fn raw(self) -> u64 { self.0 }
}

struct Entry {
    generation: u32,
    kind: AdeshV2HandleKind,
    value: Arc<dyn Any + Send + Sync>,
}

struct Table {
    runtime_id: u16,
    slots: Vec<Option<Entry>>,
    generations: Vec<u32>,
}

pub struct AdeshV2Runtime {
    table: Mutex<Table>,
}

impl AdeshV2Runtime {
    pub fn new(runtime_id: u16) -> Self {
        assert_ne!(runtime_id, 0, "runtime id zero is reserved");
        Self { table: Mutex::new(Table { runtime_id, slots: Vec::new(), generations: Vec::new() }) }
    }

    pub fn insert<T: Any + Send + Sync>(&self, kind: AdeshV2HandleKind, value: T) -> Result<AdeshV2Handle, AdeshV2Status> {
        let mut table = self.table.lock().map_err(|_| AdeshV2Status::RuntimeFailure)?;
        let slot = table.slots.iter().enumerate().find_map(|(index, entry)| {
            (entry.is_none() && table.generations[index] != 0).then_some(index)
        }).unwrap_or_else(|| {
            table.slots.push(None);
            table.generations.push(1);
            table.slots.len() - 1
        });
        let generation = table.generations[slot];
        let handle = AdeshV2Handle::pack(table.runtime_id, generation, slot as u32, kind)
            .ok_or(AdeshV2Status::AllocationFailed)?;
        table.slots[slot] = Some(Entry { generation, kind, value: Arc::new(value) });
        Ok(handle)
    }

    fn locate<'a>(table: &'a Table, handle: AdeshV2Handle, expected: Option<AdeshV2HandleKind>) -> Result<&'a Entry, AdeshV2Status> {
        let (runtime, generation, slot, raw_kind) = handle.unpack();
        if runtime != table.runtime_id { return Err(AdeshV2Status::InvalidHandle); }
        let entry = table.slots.get(slot as usize).and_then(Option::as_ref).ok_or(AdeshV2Status::StaleHandle)?;
        if entry.generation != generation { return Err(AdeshV2Status::StaleHandle); }
        if entry.kind as u8 != raw_kind { return Err(AdeshV2Status::InvalidHandle); }
        if expected.is_some_and(|kind| kind != entry.kind) { return Err(AdeshV2Status::TypeMismatch); }
        Ok(entry)
    }

    pub fn contains(&self, handle: AdeshV2Handle, expected: Option<AdeshV2HandleKind>) -> AdeshV2Status {
        match self.table.lock() {
            Ok(table) => Self::locate(&table, handle, expected).map(|_| AdeshV2Status::Ok).unwrap_or_else(|e| e),
            Err(_) => AdeshV2Status::RuntimeFailure,
        }
    }

    pub fn release(&self, handle: AdeshV2Handle, expected: Option<AdeshV2HandleKind>) -> AdeshV2Status {
        let mut table = match self.table.lock() { Ok(table) => table, Err(_) => return AdeshV2Status::RuntimeFailure };
        let (_, generation, slot, _) = handle.unpack();
        if let Err(status) = Self::locate(&table, handle, expected) { return status; }
        let slot = slot as usize;
        table.slots[slot] = None;
        let next = table.generations[slot].checked_add(1);
        table.generations[slot] = match next {
            Some(value) if value <= AdeshV2Handle::GENERATION_MASK as u32 => value,
            _ => 0,
        };
        let _ = generation;
        AdeshV2Status::Ok
    }

    pub fn get<T: Any + Send + Sync>(&self, handle: AdeshV2Handle, kind: AdeshV2HandleKind) -> Result<Arc<T>, AdeshV2Status> {
        let table = self.table.lock().map_err(|_| AdeshV2Status::RuntimeFailure)?;
        let entry = Self::locate(&table, handle, Some(kind))?;
        entry.value.clone().downcast::<T>().map_err(|_| AdeshV2Status::TypeMismatch)
    }
}

pub fn ffi_guard<T>(fallback: T, f: impl FnOnce() -> T) -> T {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => value,
        Err(_) => fallback,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn adesh_runtime_v2_negotiate(
    request: *const AdeshV2VersionRequest,
    response: *mut AdeshV2VersionResponse,
) -> AdeshV2Status {
    ffi_guard(AdeshV2Status::Panic, || {
        if request.is_null() || response.is_null() { return AdeshV2Status::InvalidPointer; }
        // SAFETY: this function is an unsafe FFI contract; callers must pass
        // valid, writable objects for the declared sizes. Null is rejected
        // before dereference, but Rust cannot prove foreign pointer validity.
        let request = unsafe { &*request };
        let response = unsafe { &mut *response };
        if request.size < std::mem::size_of::<AdeshV2VersionRequest>() as u32
            || response.size < std::mem::size_of::<AdeshV2VersionResponse>() as u32
        { return AdeshV2Status::InvalidArgument; }
        if request.major != ADESH_RUNTIME_ABI_V2_MAJOR { return AdeshV2Status::Unsupported; }
        let supported = ADESH_RUNTIME_ABI_V2_FEATURE_HANDLES | ADESH_RUNTIME_ABI_V2_FEATURE_PANIC_STATUS;
        response.major = ADESH_RUNTIME_ABI_V2_MAJOR;
        response.minor = ADESH_RUNTIME_ABI_V2_MINOR;
        response.features = request.features & supported;
        response.status = AdeshV2Status::Ok;
        AdeshV2Status::Ok
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_stable() {
        assert_eq!(std::mem::size_of::<AdeshV2Value>(), 16);
        assert_eq!(std::mem::align_of::<AdeshV2Value>(), 8);
        assert_eq!(std::mem::size_of::<AdeshV2Bytes>(), 32);
        assert_eq!(std::mem::align_of::<AdeshV2Bytes>(), 8);
    }

    #[test]
    fn handles_reject_stale_forged_and_cross_runtime() {
        let a = AdeshV2Runtime::new(1);
        let b = AdeshV2Runtime::new(2);
        let handle = a.insert(AdeshV2HandleKind::Value, 42_u64).unwrap();
        assert_eq!(a.contains(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::Ok);
        assert_eq!(b.contains(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::InvalidHandle);
        assert_eq!(a.release(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::Ok);
        assert_eq!(a.contains(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::StaleHandle);
        assert_eq!(a.release(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::StaleHandle);
        assert_eq!(a.contains(AdeshV2Handle(0), None), AdeshV2Status::InvalidHandle);
    }

    #[test]
    fn panic_is_contained() {
        assert_eq!(ffi_guard(7_u32, || panic!("boundary")), 7);
    }

    #[test]
    fn concurrent_lookup_and_release_are_serialized() {
        let runtime = std::sync::Arc::new(AdeshV2Runtime::new(9));
        let handle = runtime.insert(AdeshV2HandleKind::Value, 99_u64).unwrap();
        let mut workers = Vec::new();
        for _ in 0..8 {
            let runtime = std::sync::Arc::clone(&runtime);
            workers.push(std::thread::spawn(move || {
                for _ in 0..100 {
                    let _ = runtime.contains(handle, Some(AdeshV2HandleKind::Value));
                }
            }));
        }
        assert_eq!(runtime.release(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::Ok);
        for worker in workers { worker.join().unwrap(); }
        assert_eq!(runtime.contains(handle, Some(AdeshV2HandleKind::Value)), AdeshV2Status::StaleHandle);
    }
}
