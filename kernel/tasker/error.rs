//! Module sur la gestion des erreurs liées à l'ordonnanceur.

use super::{PId, TId};

/// Type centralisant les erreurs de l'interface de gestion des processus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskerError {
    /// On ne trouve pas de processus avec l'identifiant en paramètre.
    ProcessNotFound(PId),

    /// On ne trouve pas de thread avec l'identifiant en paramètre.
    ThreadNotFound(TId),

    /// On manipule un processus n'ayant pas le type auquel on s'attendait.
    WrongProcessKind,

    /// On essaie d'ajouter un élément qui existe déjà.
    AlreadyExists,

    /// On essaie de charger un exécutable mais il y a une erreur quelconque.
    ElfLoadingFailed
}

/// Interface de manipulation des resultats pouvant renvoyer des Result.
pub type TaskerResult<T> = Result<T, TaskerError>;
