//! The texts of the interface, in English and Spanish.

#[derive(Debug)]
pub(crate) struct Texts {
    pub(crate) starting: &'static str,
    pub(crate) closing: &'static str,
    pub(crate) closing_after_book: &'static str,
    pub(crate) cannot_start: &'static str,
    pub(crate) no_free_port: fn(u16) -> String,
    pub(crate) no_home_folder: &'static str,
    pub(crate) already_open: &'static str,
    pub(crate) no_access: fn(&str) -> String,
    pub(crate) damaged: fn(&str) -> String,
    pub(crate) try_again: &'static str,

    pub(crate) waiting: &'static str,
    pub(crate) how_to_connect: &'static str,
    pub(crate) manual_address: fn(&str) -> String,
    pub(crate) no_network: &'static str,
    pub(crate) not_discoverable: &'static str,
    pub(crate) wrong_password: &'static str,
    pub(crate) connection_lost: &'static str,
    pub(crate) connected: &'static str,
    pub(crate) free: fn(&str) -> String,
    pub(crate) disconnect: &'static str,
    pub(crate) disconnecting: &'static str,

    pub(crate) no_books: &'static str,
    pub(crate) formats: &'static str,
    pub(crate) drop_books: &'static str,
    pub(crate) add_books: &'static str,
    pub(crate) add_folder: &'static str,
    pub(crate) transfer_queue: &'static str,
    /// Takes how many books were sent and how many there are.
    pub(crate) sent_count: fn(usize, usize) -> String,
    pub(crate) sending: &'static str,
    pub(crate) waiting_turn: &'static str,
    pub(crate) completed: &'static str,
    pub(crate) clear: &'static str,
    pub(crate) remove: &'static str,
    pub(crate) unsupported_format: &'static str,
    pub(crate) unreadable: &'static str,
    pub(crate) rejected: fn(&str) -> String,
    pub(crate) adding: &'static str,
    pub(crate) not_a_book: &'static str,
    pub(crate) empty_file: &'static str,
    pub(crate) empty_folder: &'static str,
    pub(crate) invalid_name: &'static str,
    pub(crate) no_permission: &'static str,
    pub(crate) more_rejected: fn(usize) -> String,
    pub(crate) dismiss: &'static str,

    pub(crate) settings: &'static str,
    pub(crate) password: &'static str,
    pub(crate) password_hint: &'static str,
    pub(crate) port: &'static str,
    pub(crate) port_hint: &'static str,
    pub(crate) port_error: &'static str,
    pub(crate) busy: &'static str,
    pub(crate) finder_action: &'static str,
    pub(crate) finder_action_hint: &'static str,
    pub(crate) save: &'static str,
    pub(crate) cancel: &'static str,

    pub(crate) open: &'static str,
    pub(crate) quit: &'static str,
}

impl Texts {
    /// The texts in the language of the system, or in English.
    pub(crate) fn of_system() -> &'static Self {
        match sys_locale::get_locale() {
            Some(locale) if locale.starts_with("es") => &SPANISH,
            _ => &ENGLISH,
        }
    }
}

static ENGLISH: Texts = Texts {
    starting: "Starting…",
    closing: "Closing…",
    closing_after_book: "Closing after the current book…",
    cannot_start: "Tomacko could not start",
    no_free_port: |port| format!("Port {port} and the ones after it are taken or not allowed."),
    no_home_folder: "This system has no folder for the data of its applications.",
    already_open: "It is already open in another window.",
    no_access: |path| format!("{path} cannot be read or written."),
    damaged: |path| format!("{path} has a mistake. Fix it or delete it."),
    try_again: "Try again",

    waiting: "Waiting for your e-reader",
    how_to_connect: "In KOReader, open Tools > Calibre and tap Connect.",
    manual_address: |address| {
        format!(
            "It has to be on the same Wi-Fi network as this computer. If it does not find it, \
             enter {address} as server address."
        )
    },
    no_network: "This computer is not connected to any network.",
    not_discoverable: "Another program, maybe calibre, keeps your e-reader from finding this \
                       computer. Close it or enter the address by hand.",
    wrong_password: "The password of your e-reader does not match the one in Settings.",
    connection_lost: "The connection was lost. Connect again to continue where it stopped.",
    connected: "Connected",
    free: |space| format!("{space} free"),
    disconnect: "Disconnect",
    disconnecting: "Disconnecting…",

    no_books: "No books to send",
    formats: "KOReader opens EPUB, PDF, MOBI, FB2, CBZ and more",
    drop_books: "Drop to add them",
    add_books: "Add books",
    add_folder: "Add folder",
    transfer_queue: "Transfer queue",
    sent_count: |sent, total| format!("{sent} of {total} sent"),
    sending: "Sending",
    waiting_turn: "Waiting",
    completed: "Completed",
    clear: "Clear",
    remove: "Remove",
    unsupported_format: "Your e-reader does not open this format",
    unreadable: "The file was moved, changed or cannot be read",
    rejected: |reason| format!("Your e-reader refused it: {reason}"),
    adding: "Adding…",
    not_a_book: "KOReader does not open this kind of file",
    empty_file: "the file is empty",
    empty_folder: "the folder has no books",
    invalid_name: "the name has invalid characters",
    no_permission: "it cannot be read",
    more_rejected: |count| format!("And {count} more that could not be added"),
    dismiss: "Dismiss",

    settings: "Settings",
    password: "Password",
    password_hint: "Optional, and the same as in KOReader",
    port: "Port",
    port_hint: "If it is taken, the next free one is used",
    port_error: "Enter a number between 1 and 65535",
    busy: "You can save once the books in progress are done",
    finder_action: "Add “Send to Kindle with Tomacko” to Finder",
    finder_action_hint: "Right-click your books and open Quick Actions. If it is not there yet, \
                         restart Finder.",
    save: "Save",
    cancel: "Cancel",

    open: "Open Tomacko",
    quit: "Quit",
};

static SPANISH: Texts = Texts {
    starting: "Iniciando…",
    closing: "Cerrando…",
    closing_after_book: "Cerrando después del libro actual…",
    cannot_start: "Tomacko no pudo iniciar",
    no_free_port: |port| {
        format!("El puerto {port} y los que le siguen están ocupados o no se pueden usar.")
    },
    no_home_folder: "Este sistema no tiene una carpeta para los datos de sus aplicaciones.",
    already_open: "Ya está abierto en otra ventana.",
    no_access: |path| format!("No se puede leer o escribir {path}."),
    damaged: |path| format!("{path} tiene un error. Corregilo o borralo."),
    try_again: "Reintentar",

    waiting: "Esperando a tu lector",
    how_to_connect: "En KOReader, abrí Herramientas > Calibre y tocá Conectar.",
    manual_address: |address| {
        format!(
            "Tiene que estar en la misma red Wi-Fi que esta computadora. Si no la encuentra, \
             poné {address} como dirección del servidor."
        )
    },
    no_network: "Esta computadora no está conectada a ninguna red.",
    not_discoverable: "Otro programa, quizás calibre, impide que tu lector encuentre esta \
                       computadora. Cerralo o poné la dirección a mano.",
    wrong_password: "La contraseña de tu lector no coincide con la de Ajustes.",
    connection_lost: "Se perdió la conexión. Volvé a conectar para seguir donde quedó.",
    connected: "Conectado",
    free: |space| format!("{} libres", space.replace('.', ",")),
    disconnect: "Desconectar",
    disconnecting: "Desconectando…",

    no_books: "No hay libros para enviar",
    formats: "KOReader abre EPUB, PDF, MOBI, FB2, CBZ y más",
    drop_books: "Soltá para agregarlos",
    add_books: "Agregar libros",
    add_folder: "Agregar carpeta",
    transfer_queue: "Cola de envío",
    sent_count: |sent, total| match total {
        1 => format!("{sent} de 1 enviado"),
        _ => format!("{sent} de {total} enviados"),
    },
    sending: "Enviando",
    waiting_turn: "En espera",
    completed: "Completados",
    clear: "Limpiar",
    remove: "Quitar",
    unsupported_format: "Tu lector no abre este formato",
    unreadable: "El archivo se movió, cambió o no se puede leer",
    rejected: |reason| format!("Tu lector lo rechazó: {reason}"),
    adding: "Agregando…",
    not_a_book: "KOReader no abre este tipo de archivo",
    empty_file: "el archivo está vacío",
    empty_folder: "la carpeta no tiene libros",
    invalid_name: "el nombre tiene caracteres inválidos",
    no_permission: "no se puede leer",
    more_rejected: |count| match count {
        1 => "Y 1 más que no se pudo agregar".to_owned(),
        _ => format!("Y {count} más que no se pudieron agregar"),
    },
    dismiss: "Cerrar",

    settings: "Ajustes",
    password: "Contraseña",
    password_hint: "Opcional, y la misma que en KOReader",
    port: "Puerto",
    port_hint: "Si está ocupado, se usa el siguiente libre",
    port_error: "Ingresá un número entre 1 y 65535",
    busy: "Vas a poder guardar cuando terminen los libros en curso",
    finder_action: "Agregar “Send to Kindle with Tomacko” a Finder",
    finder_action_hint: "Hacé clic derecho en tus libros y abrí Acciones rápidas. Si todavía no \
                         aparece, reiniciá Finder.",
    save: "Guardar",
    cancel: "Cancelar",

    open: "Abrir Tomacko",
    quit: "Salir",
};
