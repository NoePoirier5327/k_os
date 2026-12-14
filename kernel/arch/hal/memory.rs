//! Module de gestion des allocations mémoires globales.

use super::paging::{PhysFrame, Page, PageFlags};
use super::error::MemoryAllocationError;
use super::addr::{PhysAddr, VirtAddr};

#[cfg(target_arch = "x86_64")]
pub use crate::arch::x86_64::memory::{new_user_mapper, init_kernel_memory, X86_64FrameAllocator as FrameAllocator, X86_64Mapper as Mapper};


/// Frame allocator global indépendant du matériel cible.
pub trait FrameAllocatorTrait {
    /// Alloue un cadre physique et le renvoie
    /// Si erreur quelconque, renvoie None.
    fn allocate_frame(&mut self) -> Option<PhysFrame>;

    /// Désalloue le cadre physique en paramètre.
    fn deallocate_frame(&mut self, frame: PhysFrame);
}

/// Mapper de page dans l'alloueur de cadre au dessus.
pub trait MapperTrait {
    /// Mappe une page virtuelle vers une frame physique, la page est mapper selon un mot de droit
    /// géré par le type PageFlags.
    ///
    /// # Safety
    /// L'appelant doit garantir que la plage d'adresses à mapper n'écrase pas le noyau.
    unsafe fn map_to(
        &mut self,
        page: Page,
        frame: PhysFrame,
        flags: PageFlags,
        allocator: &mut dyn FrameAllocatorTrait
    ) -> Result<(), MemoryAllocationError>;

    /// Supprime le mappage de la page en paramètre et renvoie son cadre physique.
    /// Si quelconque erreur, renvoie un message d'erreur.
    ///
    /// # Safety
    /// L'appelant doit s'assurer qu'il ne supprime pas le mappage d'une page noyau.
    unsafe fn unmap(
        &mut self,
        page: Page
    ) -> Result<PhysFrame, MemoryAllocationError>;

    /// Traduit l'adresse virtuelle en paramètre en adresse physique.
    fn translate(
        &self,
        vaddr: VirtAddr
    ) -> Option<PhysAddr>;

    /// Défini ce mapper comme courant dans la mémoire.
    unsafe fn set_as_current(&self);
}

/// Représente une organisation générique de la mémoire.
pub trait MemoryLayout {
    fn get_user_pages_start(&self) -> u64;
    fn get_user_pages_end(&self) -> u64;

    fn get_kernel_pages_start(&self) -> u64;
    fn get_kernel_pages_end(&self) -> u64;

    fn get_kernel_heap_start(&self) -> u64;
    fn get_kernel_heap_end(&self) -> u64;

    fn get_kernel_stack_region_start(&self) -> u64;
    fn get_kernel_stack_region_end(&self) -> u64;

    fn get_user_stack_region_start(&self) -> u64;
    fn get_user_stack_regions_end(&self) -> u64;

    fn get_stack_guard_size(&self) -> usize;
}
