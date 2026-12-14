//! Module de manipulation de l'adressage dans le noyau k_os, implémente les adresses physique et
//! les adresses virtuelles etc...

use super::alignement::align_down;

/// Représente une adresse mémoire physique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhysAddr(u64);

impl PhysAddr {
    pub fn new(addr: u64) -> Self {
        Self (addr)
    }

    /// Renvoie l'adresse interne sous forme de u64.
    pub fn as_u64(&self) -> u64 {
        self.0
    }
}

/// Représente une adresse mémoire virtuelle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VirtAddr(u64);

impl VirtAddr {
    pub fn new(addr: u64) -> Self {
        Self (addr)
    }

    pub fn as_u64(&self) -> u64 {
        self.0
    }

    pub fn as_ptr<T>(self) -> *const T {
        self.0 as *const T
    }

    pub fn as_mut_ptr<T>(self) -> *mut T {
        self.0 as *mut T
    }

    /// Vérifie que l'adresse interne est alignée du nombre de bits en paramètre.
    pub fn is_aligned(&self, alignment: u64) -> bool {
        alignment.is_power_of_two() && (self.0 & (alignment - 1)) == 0
    }

    /// Renvoie l'adresse interne alignée vers le bas.
    ///
    /// # Panic
    /// Si alignment n'est pas une puissance de deux alors la fonction panique.
    pub fn align_down(&self, alignment: u64) -> Self {
        VirtAddr::new(align_down(self.0, alignment))
    }
}

