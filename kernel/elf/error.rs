//! Module de définition des types d'erreurs dans le module elf du noyau.

/// Erreurs liées à la manipulation du format elf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElfError {
    /// Le format de l'éxécutable n'est pas un elf.
    InvalidFormat,
}

/// Wrapper sur le type de résultat sur la manipulation du format elf.
pub type ElfResult<T> = Result<T, ElfError>;
