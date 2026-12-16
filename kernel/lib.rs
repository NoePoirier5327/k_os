//! Point d'entrée du noyau kos.
//!
//! La fonction chargé par grub au démarrage dans boot/src/boot.asm est `kernel_init`.
//!
//! Elle initialise les composantes mémoires et processeur avant de passer sur `kernel_main` dans
//! laquelle le kernel est en mode stable, cette fonction charge l'espace utilisateur.

#![no_std]
#![no_main]

#![feature(abi_x86_interrupt)]

extern crate alloc;

pub mod tasker;
pub mod message;
pub mod vga_buffer;
pub mod memory;
pub mod arch;
pub mod syscall;
pub mod fs;
pub mod elf;

use core::panic::PanicInfo;
use arch::{INTERRUPTION_CONTROLLER, CPU_CONTEXT, SYSCALL_INTERFACE};
use arch::hal::instructions::hlt_loop;
use arch::hal::interrupts::InterruptionController;
use arch::hal::cpu::CpuContext;
use arch::hal::syscalls::SyscallInterface;
use tasker::Tasker;
use memory::MemoryInterface;
use memory::stack::KernelStack16Kib;


/// Fonction principale du noyau, est chargée après que le noyau se soit initialisé sur sa pile de
/// démarrage.
/// Est jugée suffisemment stable pour charger l'espace utilisateur.
pub extern "C" fn kernel_main() -> ! {
    // On termine l'initilisation des composantes qui ont besoin de la pile finale.
    crate::disp_info!("Initializing the tasker.");
    Tasker::init();

    crate::disp_info!("Initializing the syscall support.");
    SYSCALL_INTERFACE.init();

    crate::disp_info!("Enabling cpu's interruptions.");
    x86_64::instructions::interrupts::enable();

    crate::disp_info!("Cleaning screen to enter user space.");
    vga_buffer::clear_screen();

    Tasker::on_instance(|tasker| {
        static ELF_BYTES: &elf::AlignedElfBinary<[u8]> = &elf::AlignedElfBinary(*include_bytes!("../user/hello_world/hello"));
        let _ = tasker.create_user_process_with_elf_entry("Hello", 0, &ELF_BYTES.0)
            .expect("An error occured during a user process creation ");
    });

    // On attend une nouvelle intérruption de séquence.
    arch::hal::instructions::hlt_loop();
}

/// Fonction de démarrage du noyau, elle est appelée par grub après son chargement.
/// "no_mangle" garde le nom "kernel_init" intact pour que l'assembleur le trouve.
///
/// # Argument
/// * `multiboot_info_ptr` : pointeur multiboot2 permettant la cartographie de la mémoire pour être utilisé par le noyau ensuite.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_init(multiboot2_info_ptr : u64) -> ! {   
    // On initialise les composantes mémoire globale avant le kernel.
    let phys_mem_offset = 0xFFFF_8000_0000_0000u64;

    // On initialise l'affichage.
    vga_buffer::init(phys_mem_offset);

    // On vérifie la validitée du pointeur multiboot2 en paramètre.
    if multiboot2_info_ptr == 0 {
        panic!("The multiboot2 information pointer is null.");
    }

    if !multiboot2_info_ptr.is_multiple_of(8) {
        crate::disp_warning!("Unaligned multiboot2 information pointer.");
    }

    crate::disp_info!("Initializing the cpu execution context.");
    CPU_CONTEXT.init();

    crate::disp_info!("Initializing the interruption controller.");
    { INTERRUPTION_CONTROLLER.lock().init(); }

    // On initialise le kernel.
    crate::disp_info!("Initializing the memory interface.");
    MemoryInterface::init(phys_mem_offset, multiboot2_info_ptr);

    crate::disp_info!("Initializing the kernel heap.");
    MemoryInterface::with_allocator(|frame_allocator, mapper| {
        memory::heap::init_heap(mapper, frame_allocator)
            .expect("Failed to initialize kernel's heap ");
    });

    crate::disp_info!("Switching main kernel thread stack to a clean one.");
    unsafe {
        let stack_top = MemoryInterface::on_instance_mut(|mem| mem.allocate_stack_top());

        let stack = KernelStack16Kib::allocate(stack_top).expect("Failed to allocate new kernel stack.");
        core::mem::forget(stack); // Cette pile vie toute la durée de vie du kernel donc pas besoin de la désallouer.

        enter_kernel_main(stack_top.as_u64(), kernel_main)  // Ne revient jamais à l'appelant.
    }
}

/// Trampoline entre `kernel_init` et `kernel_main`, place le nouveau pointeur de pile sain avant 
/// de sauter vers `kernel_main`.
///
/// # Arguments
/// * `stack_top` nouveau sommet de pile noyau principale chargé par la fonction.
/// * `continuation` adresse vers `kernel_main`.
#[unsafe(naked)]
unsafe extern "sysv64" fn enter_kernel_main(stack_top: u64, continuation: extern "C" fn() -> !) -> ! {
    core::arch::naked_asm!(
        "mov rsp, rdi", // On charge la nouvelle pile.
        "and rsp, -16", // On vérifie l'alignement.
        "call rsi",     // On appelle kernel_main.
        "ud2"           // Lève une erreur si on revient.
    )
}

/// Interface de gestion de la panique.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    use vga_buffer::{set_writer_color, set_default_writer_color, Color};

    set_default_writer_color();
    print!("[");
    set_writer_color(Color::Red, Color::Black);
    print!("PANIC!");
    set_default_writer_color();
    println!("]\n{}", info);

    hlt_loop();
}
