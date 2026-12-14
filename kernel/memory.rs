//! Module global de la gestion de mémoire.

use spin::{Once, Mutex};
use stack::KernelStackAllocator;
use crate::arch::without_interrupts;
use crate::arch::hal::memory::{FrameAllocator, Mapper, init_kernel_memory};
use crate::arch::hal::addr::{VirtAddr, PhysAddr};

pub mod string;
pub mod heap;
pub mod stack;

static INSTANCE: Once<Mutex<MemoryInterface>> = Once::new();
static FRAME_ALLOCATOR: Once<Mutex<FrameAllocator>> = Once::new();
static MAPPER: Once<Mutex<Mapper>> = Once::new();

/// Interface vers la manipulation de la mémoire du noyau comme l'allocation de nouvelle frame ou de
/// nouvelles piles dans le noyau.
pub struct MemoryInterface {
    /// Offset sur la mémoire physique du noyau.
    phys_mem_offset: PhysAddr,

    /// Alloueur de pile noyau.
    stack_top_allocator: KernelStackAllocator
}

impl MemoryInterface {
    /// Initialise l'interface de manipulation de la mémoire du noyau.
    ///
    /// # Arguments
    /// * `phys_mem_offset` offset sur la mémoire physique du noyau.
    /// * `multiboot2_info_ptr` pointeur la table de démarrage multiboot2.
    pub fn init(phys_mem_offset: u64, multiboot2_info_ptr: u64) {
        let phys_mem_offset = PhysAddr::new(phys_mem_offset);
        let (frame_allocator, mapper) = unsafe { init_kernel_memory(phys_mem_offset, multiboot2_info_ptr) };

        FRAME_ALLOCATOR.call_once(|| Mutex::new(frame_allocator));
        MAPPER.call_once(|| Mutex::new(mapper));

        INSTANCE.call_once(|| 
            Mutex::new(
                Self {
                    phys_mem_offset,
                    stack_top_allocator: KernelStackAllocator::new()
                }
            )
        );
    }

    /// Accesseur vers l'offset de la mémoire physique.
    #[inline]
    pub fn get_phys_mem_offset(&self) -> PhysAddr {
        self.phys_mem_offset
    }

    /// Alloue une nouvelle pile noyau dans les pages dédiées.
    #[inline]
    pub fn allocate_stack_top(&mut self) -> VirtAddr {
        self.stack_top_allocator.allocate_top()
    }

    /// Désalloue le haut de pile noyau en paramètre.
    #[inline]
    pub fn deallocate_stack_top(&mut self, stack_top: VirtAddr) {
        self.stack_top_allocator.deallocate_top(stack_top);
    }

    /// Renvoie un accès en lecture vers l'interface de la mémoire courante au noyau.
    /// Gère le temps de vie et d'accès du mutex interne.
    ///
    /// # Panic
    /// Si l'interface n'est pas initialisée alors Kernel panic.
    // NOTE Ne désactive pas les interruptions à l'appel.
    pub fn on_instance<R>(f: impl FnOnce(&MemoryInterface) -> R) -> R {
        let kernel = INSTANCE.get().expect("The memory manipulation interface is not initialized.");
        let guard = kernel.lock();
        f(&guard)
    }

    /// Renvoie un accès mutable vers l'interface de la mémoire courante au noyau.
    /// Gère le temps de vie et l'accès au mutex interne.
    ///
    /// # Panic
    /// Si l'interface n'est pas initialisée alors Kernel panic.
    // NOTE Ne désactive pas les interruptions à l'appel.
    pub fn on_instance_mut<R>(f: impl FnOnce(&mut MemoryInterface) -> R) -> R {
        let kernel = INSTANCE.get().expect("The memory manipulation interface is not initialized.");
        let mut guard = kernel.lock();
        f(&mut guard)
    }

    /// Accesseur sur le frame_allocator du noyau.
    /// Gère le temps de validité du mutex interne.
    /// Empêche les interruptions durant l'appel.
    pub fn with_frame_allocator<R>(f: impl FnOnce(&mut FrameAllocator) -> R) -> R {
        let frame_allocator = FRAME_ALLOCATOR
            .get()
            .expect("The frame allocator is not initialized.");

        without_interrupts(|| {
            let mut guard = frame_allocator.lock();
            f(&mut guard)
        })
    }

    /// Accesseur de l'instance du mapper kernel.
    /// Gère les temps de validité du mutex interne.
    /// Empêche les interruptions durant l'appel.
    pub fn with_mapper<R>(f: impl FnOnce(&mut Mapper) -> R) -> R {
        let mapper = MAPPER
            .get()
            .expect("The kernel mapper is not initialized.");

        without_interrupts(|| {
            let mut guard = mapper.lock();
            f(&mut guard)
        })
    }

    /// Accesseur du frame allocator et du mapper du noyau en même temps.
    /// Gère leurs temps de validité.
    /// Empêche les interruptions durant l'appel.
    pub fn with_allocator<R>(
        f: impl FnOnce(&mut FrameAllocator, &mut Mapper) -> R
    ) -> R {
        let frame_allocator = FRAME_ALLOCATOR
            .get()
            .expect("The kernel frame allocator is not initialized.");

        let mapper = MAPPER
            .get()
            .expect("The kernel mapper is not initialized.");

        without_interrupts(|| {
            let mut allocator_guard = frame_allocator.lock();
            let mut mapper_guard = mapper.lock();
            f(&mut allocator_guard, &mut mapper_guard)
        })
    }
}
