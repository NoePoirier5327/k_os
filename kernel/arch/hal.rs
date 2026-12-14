//! Module d'abstraction de l'architecture cible, implémente des types de manipulation des
//! interruptions matériel, du contexte cpu, des appels systèmes, des adresses mémoire etc...

pub mod interrupts;
pub mod cpu;
pub mod syscalls;
pub mod memory;
pub mod instructions;
pub mod addr;
pub mod alignement;
pub mod paging;
pub mod error;
