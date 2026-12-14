//! Module d'affichage de caractère dans le buffer vga.

// TODO Gérer l'affichage des accents de UTF-8 vers CP437

use core::{fmt, str};
use spin::{Mutex, Once};
use volatile::Volatile;


/// Interface d'ecriture globale dans le buffer vga. <br>
/// Elle est chargée en tant que static à partir du moment où le processeur l'appelle
/// et elle utilise une sémaphore pour bloquer son accès à chaques utilisations.
static WRITER: Once<Mutex<Writer>> = Once::new(); 

/// Créer un nouveau wirter vga global.
///
/// # Argument
/// * `physical_memory_offset`: offset de la mémoire physique pour aller chercher l'adresse vga.
pub fn init(physical_memory_offset: u64) {
    WRITER.call_once(|| {
        Mutex::new(Writer { 
            column_position: 0,
            line_position: 0,
            color_code: ColorCode::new(Color::LightGray, Color::Black),
            buffer: unsafe {
                &mut *((0xB8000 + physical_memory_offset) as *mut Buffer)
            }
        })
    });
}

/// Type énuméré représentant les couleurs affichables à l'écran par le buffer vga.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

impl Color {
    /// Renvoie la couleur correspondante au code en paramètre.
    pub fn from_code_to_color(code : u8) -> Self {
        match code {
            0 => Color::Black,
            1 => Color::Blue,
            2 => Color::Green,
            3 => Color::Cyan,
            4 => Color::Red,
            5 => Color::Magenta,
            6 => Color::Brown,
            7 => Color::LightGray,
            8 => Color::DarkGray,
            9 => Color::LightBlue,
            10 => Color::LightGreen,
            11 => Color::LightCyan,
            12 => Color::LightRed,
            13 => Color::Pink,
            14 => Color::Yellow,
            15 => Color::White,

            _ => {
                panic!("Unknown color code : {}", code);
            }
        }
    }
}


/// Structure de donnée représentant le couple de couleur d'un caractère affichable à l'écran. <br>
/// Composé d'une couleur pour le caractère et d'une couleur pour le fond.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
struct ColorCode(u8);

impl ColorCode {
    /// Fonction de création de couples de couleurs pour les caractères d'une string.
    ///
    /// # Arguments
    /// * `foreground` : couleur d'affichage du caractère.
    /// * `background` : couleur d'affichage du fond du caractère.
    ///
    /// # Return
    /// Instance de color_code.
    fn new(foreground: Color, background: Color) -> ColorCode {
        ColorCode((background as u8) << 4 | (foreground as u8))
    }
}


/// Structure de donnée représentant un caractère affichable à l'écran.<br>
/// Elle est composée d'un caractère à afficher et de sa couleur sur l'écran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct ScreenChar {
    ascii_character: u8,
    color_code: ColorCode,
}

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;

/// Structure représentant la matrice de caractère composant l'écran.
#[repr(transparent)]
struct Buffer {
    chars: [Volatile<ScreenChar>; BUFFER_WIDTH * BUFFER_HEIGHT],
}

/// Structure de contrôle de l'affichage de caractères.
pub struct Writer {
    column_position: usize,
    line_position: usize,
    color_code: ColorCode,
    buffer: &'static mut Buffer,
}

impl Writer {
    /// Fonction gérant le cas où l'on rencontre le caractère de nouvelle ligne.<br>
    /// Elle remonte l'affichage et supprime la ligne qui sort du buffer..
    fn new_line(&mut self) {
        // Dans tous les cas, on replace l'indice de colonne en début de ligne.
        self.column_position = 0;

        // Si self.line_position != BUFFER_HEIGHT - 1 alors
        // on déplace la ligne cible vers le bas.
        if self.line_position != BUFFER_HEIGHT - 1 {
            self.line_position += 1;
            return;
        }

        // sinon, on décale tous les caractères vers le haut ce qui fait que la ligne d'indice 0 est réécrite.
        for row in 0..BUFFER_HEIGHT-1 {
            for col in 0..BUFFER_WIDTH {
                // On prend le caractère de la ligne sous row.
                let index = (row + 1) * BUFFER_WIDTH + col;
                let character = self.buffer.chars[index].read();

                // Pour le placer sur la ligne à row.
                let index = row * BUFFER_WIDTH + col;
                self.buffer.chars[index].write(character);
            }
        }

        // Puis, on néttoie la ligne du bas.
        self.clear_row(BUFFER_HEIGHT - 1);
    }

    /// Fonction de supression de ligne dans l'affichage.
    ///
    /// # Argument
    /// * `row` : ligne à vider
    fn clear_row(&mut self, row: usize) {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: self.color_code,
        };
        for col in 0..BUFFER_WIDTH {
            let index = row * BUFFER_WIDTH + col;
            self.buffer.chars[index].write(blank);
        }
    }

    /// Fonction d'affichage d'un caractère sur le buffer vga.<br>
    /// Si on dépasse la plage d'affichage du buffer courant, on se place sur une nouvelle ligne
    /// et on affiche.
    ///
    /// # Argument
    /// * `byte` : caractère à afficher.
    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column_position >= BUFFER_WIDTH {
                    self.new_line();
                }

                //let row = BUFFER_HEIGHT - 1;
                let row = self.line_position;
                let col = self.column_position;

                let color_code = self.color_code;
                let index = row * BUFFER_WIDTH + col;
                self.buffer.chars[index].write(ScreenChar {
                    ascii_character: byte,
                    color_code,
                });
                self.column_position += 1;
            }
        }
    }

    /// Fonction d'affichage de chaines de caractères sur le buffer courant.
    ///
    /// # Argument
    /// * `s` : chaine à afficher.
    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                // printable ASCII byte or newline
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                // not part of printable ASCII range
                _ => self.write_byte(0xfe),
            }

        }
    }

    /// Mutateur de la couleur du writer courant.
    ///
    /// # Arguments
    /// * `ft_color` : nouvelle couleur du texte.
    /// * `bg_color` : nouvelle couleur de fonf du texte.
    pub fn set_color(&mut self, ft_color : Color, bg_color : Color) {
        self.color_code = ColorCode::new(ft_color, bg_color);
    }

    /// Néttoie l'entièretée du buffer vga et replace les indexs d'écritures en haut de l'écran.
    pub fn clear_screen(&mut self) {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: self.color_code,
        };

        for c in &mut self.buffer.chars {
            c.write(blank);
        }

        self.column_position = 0;
        self.line_position = 0;
    }
}

/// Ajout du support des macros write! et writeln! pour qu'elles fonctionnent
/// avec le code d'affichage dans le buffer vga.
impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

/// Support de la macro print! de la librairie standard de rust.
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga_buffer::_print(format_args!($($arg)*)));
}

/// Support de la macro println! de la librairie standard de rust.
#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

/// Fonction appelée pour les print! et println!. <br>
/// Mobilise la mémoire gérée par le mutex de l'interface du writer.
/// Tant que le mutex est lock, aucune interruption processeur ne peut avoir lieu.
///
/// # Argument
/// * `args` : arguments pour l'affichage dans le writer.
#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;

    // On interrompt les interruptions pour éviter de corrompre la pile du thread courant et faire
    // en sorte que le verrou sur le writer soit libéré avant de passer à la suite.
    crate::arch::without_interrupts(|| {
        WRITER
            .get()
            .expect("The writer is not initialized.")
            .lock()
            .write_fmt(args)
            .unwrap();
    });
}

/// Mutateur de la couleur du writer vga courant.
///
/// # Arguments
/// * `ft_color` : nouvelle couleur du texte.
/// * `bg_color` : nouvelle couleur du fond du texte.
pub fn set_writer_color(ft_color : Color, bg_color : Color) {
    crate::arch::without_interrupts(|| {
        WRITER
            .get()
            .expect("The writer is not initialized.")
            .lock()
            .set_color(ft_color, bg_color);
    });
}

/// Rétabli la couleur par défaut du writer courant.
pub fn set_default_writer_color() {
    crate::arch::without_interrupts(|| {
        WRITER
            .get()
            .expect("The writer is not initialized.")
            .lock()
            .set_color(Color::LightGray, Color::Black);
    })
}

/// Néttoie le buffer vga du writer courant.
pub fn clear_screen() {
    crate::arch::without_interrupts(|| {
        WRITER
            .get()
            .expect("The writer is not initialized.")
            .lock()
            .clear_screen();
    });
}
