//! Module sur l'alignement de la mémoire dans le noyau k_os.

/// Aligne l'adresse en paramètre du nombre de bits représenté par l'alignement en paramètre.
///
/// # Panic
/// Si alignment n'est pas une puissance de deux la fonction panique.
pub const fn align_down(addr: u64, alignment: u64) -> u64 {
    if !alignment.is_power_of_two() {
        panic!("The alignment should be a power of two.");
    }

    addr & !(alignment - 1)
}
