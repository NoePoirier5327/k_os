//! Module contenant les erreurs liées à la mémoire du noyau.

/// Format d'erreur dédié à l'allocation
#[derive(Debug)]
pub enum MemoryAllocationError {
    FrameAllocationFailed,
    MappingFailed,
    UnmappingFailed,
    UnalignedAddress,
    OutOfMemory
}
