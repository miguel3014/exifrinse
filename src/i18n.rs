//! Texts of the window. A language is one `Strings` value, so the compiler
//! reports any text that is still missing. `{}` marks where a value goes.

use exifrinse::{Detail, Error, FindingKind, Note};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Spanish,
    Portuguese,
    French,
    German,
    Italian,
}

impl Language {
    pub const ALL: [Self; 6] = [
        Self::English,
        Self::Spanish,
        Self::Portuguese,
        Self::French,
        Self::German,
        Self::Italian,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::Portuguese => "pt",
            Self::French => "fr",
            Self::German => "de",
            Self::Italian => "it",
        }
    }

    /// Accepts plain codes and system locales such as `es-MX`.
    pub fn from_code(locale: &str) -> Option<Self> {
        let code = locale.split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
    }

    pub fn of_system() -> Self {
        sys_locale::get_locale()
            .and_then(|locale| Self::from_code(&locale))
            .unwrap_or(Self::English)
    }

    /// Each language is listed under its own name.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
            Self::Portuguese => "Português",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Italian => "Italiano",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Self::English => &ENGLISH,
            Self::Spanish => &SPANISH,
            Self::Portuguese => &PORTUGUESE,
            Self::French => &FRENCH,
            Self::German => &GERMAN,
            Self::Italian => &ITALIAN,
        }
    }
}

/// Singular and plural.
type Count = (&'static str, &'static str);

pub struct Strings {
    pub decimal: &'static str,
    pub drop_title: &'static str,
    pub drop_subtitle: &'static str,
    pub drop_here: &'static str,
    pub privacy: &'static str,
    pub choose_images: &'static str,
    pub add_images: &'static str,
    pub images: &'static str,
    pub clear_list: &'static str,
    pub settings: &'static str,
    pub language: &'static str,
    pub theme: &'static str,
    pub system: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub created_by: &'static str,
    pub analyzing: &'static str,
    pub cleaning: &'static str,
    pub clean: &'static str,
    pub failed: &'static str,
    pub no_traces: &'static str,
    pub traces: Count,
    pub photos: Count,
    pub fields: Count,
    pub clean_button: &'static str,
    pub analyzing_left: &'static str,
    pub cleaning_left: &'static str,
    pub saved: &'static str,
    pub nothing_to_clean: &'static str,
    pub open_folder: &'static str,
    pub neutral_names: &'static str,
    pub neutral_names_hint: &'static str,
    pub remove: &'static str,
    pub show_in_folder: &'static str,
    pub show_details: &'static str,
    pub hide_details: &'static str,
    pub found_in_file: &'static str,
    pub removed_from_copy: &'static str,

    pub device: &'static str,
    pub location: &'static str,
    pub date: &'static str,
    pub software: &'static str,
    pub color_profile: &'static str,
    pub content_credentials: &'static str,
    pub ai_label: &'static str,
    pub facebook_id: &'static str,
    pub comment: &'static str,
    pub text: &'static str,
    pub thumbnail: &'static str,
    pub trailing_data: &'static str,
    pub other: &'static str,

    pub note_rotated: &'static str,
    pub note_srgb: &'static str,
    pub note_recompressed: &'static str,
    pub note_profile_dropped: &'static str,
    pub note_animation: &'static str,

    pub error_format: &'static str,
    pub error_damaged: &'static str,
    pub error_decode: &'static str,
    pub error_encode: &'static str,
    pub error_not_clean: &'static str,
    pub error_read: &'static str,
    pub error_save: &'static str,
}

pub fn fill(text: &str, value: impl ToString) -> String {
    text.replace("{}", &value.to_string())
}

impl Strings {
    pub fn count(&self, (one, many): Count, n: usize) -> String {
        fill(if n == 1 { one } else { many }, n)
    }

    pub fn size(&self, bytes: usize) -> String {
        match bytes as f64 / 1024.0 {
            kb if kb < 1.0 => format!("{bytes} B"),
            kb if kb < 1024.0 => format!("{kb:.0} KB"),
            kb => format!("{:.1} MB", kb / 1024.0).replace('.', self.decimal),
        }
    }

    pub fn kind(&self, kind: FindingKind) -> &'static str {
        match kind {
            FindingKind::Exif => "EXIF",
            FindingKind::Xmp => "XMP",
            FindingKind::Iptc => "IPTC",
            FindingKind::Device => self.device,
            FindingKind::Location => self.location,
            FindingKind::Date => self.date,
            FindingKind::Software => self.software,
            FindingKind::ColorProfile => self.color_profile,
            FindingKind::ContentCredentials => self.content_credentials,
            FindingKind::AiLabel => self.ai_label,
            FindingKind::FacebookId => self.facebook_id,
            FindingKind::Comment => self.comment,
            FindingKind::Text => self.text,
            FindingKind::Thumbnail => self.thumbnail,
            FindingKind::TrailingData => self.trailing_data,
            FindingKind::Other => self.other,
        }
    }

    pub fn detail(&self, detail: &Detail) -> String {
        match detail {
            Detail::Text(text) => text.clone(),
            Detail::Fields(n) => self.count(self.fields, *n),
            Detail::Bytes(n) => self.size(*n),
        }
    }

    pub fn note(&self, note: Note) -> String {
        match note {
            Note::Rotated => self.note_rotated.into(),
            Note::ConvertedToSrgb => self.note_srgb.into(),
            Note::Recompressed(quality) => fill(self.note_recompressed, quality),
            Note::ProfileDropped => self.note_profile_dropped.into(),
            Note::AnimationNotAdjusted => self.note_animation.into(),
        }
    }

    pub fn error(&self, error: &Error) -> String {
        match error {
            Error::UnsupportedFormat => self.error_format.into(),
            Error::Damaged => self.error_damaged.into(),
            Error::Decode(_) => self.error_decode.into(),
            Error::Encode(_) => self.error_encode.into(),
            Error::NotClean => self.error_not_clean.into(),
            Error::Read(e) => fill(self.error_read, e),
            Error::Save(e) => fill(self.error_save, e),
        }
    }
}

const ENGLISH: Strings = Strings {
    decimal: ".",
    drop_title: "Drop your photos or folders here",
    drop_subtitle: "Removes location, device, dates and hidden labels",
    drop_here: "Drop to add",
    privacy: "Everything stays on your PC. Invisible watermarks in the pixels, such as SynthID, are not removed.",
    choose_images: "Choose images",
    add_images: "Add images",
    images: "Images",
    clear_list: "Clear list",
    settings: "Settings",
    language: "Language",
    theme: "Theme",
    system: "System",
    light: "Light",
    dark: "Dark",
    created_by: "Created by {}",
    analyzing: "Analyzing",
    cleaning: "Cleaning",
    clean: "Clean",
    failed: "Error",
    no_traces: "No traces",
    traces: ("{} trace", "{} traces"),
    photos: ("{} photo", "{} photos"),
    fields: ("{} field", "{} fields"),
    clean_button: "Clean {}",
    analyzing_left: "Analyzing… {} left",
    cleaning_left: "Cleaning… {} left",
    saved: "{} saved in the “ExifRinse” folder",
    nothing_to_clean: "Nothing to clean",
    open_folder: "Open folder",
    neutral_names: "Neutral names",
    neutral_names_hint: "Saves the copies as image-001.jpg. The original name gives clues too.",
    remove: "Remove from list",
    show_in_folder: "Show in folder",
    show_details: "Show details",
    hide_details: "Hide details",
    found_in_file: "Found in the file",
    removed_from_copy: "Removed from the copy",
    device: "Device",
    location: "GPS location",
    date: "Date",
    software: "Software",
    color_profile: "Color profile",
    content_credentials: "Content Credentials",
    ai_label: "AI label",
    facebook_id: "Facebook ID",
    comment: "Comment",
    text: "Text",
    thumbnail: "Thumbnail",
    trailing_data: "Data after the image",
    other: "Other data",
    note_rotated: "Rotation applied",
    note_srgb: "Colors converted to sRGB",
    note_recompressed: "Recompressed at quality {}",
    note_profile_dropped: "Non-RGB profile removed: colors may shift slightly",
    note_animation: "Animation: rotation or color profile removed without applying it",
    error_format: "Unsupported format. Use JPEG, PNG, WebP or GIF.",
    error_damaged: "The file is damaged or incomplete.",
    error_decode: "The image cannot be opened.",
    error_encode: "The copy could not be created.",
    error_not_clean: "The final check still found metadata, so nothing was saved.",
    error_read: "The file cannot be read: {}",
    error_save: "The copy could not be saved: {}",
};

const SPANISH: Strings = Strings {
    decimal: ",",
    drop_title: "Arrastra aquí tus fotos o carpetas",
    drop_subtitle: "Quita ubicación, dispositivo, fechas y etiquetas ocultas",
    drop_here: "Suelta para añadir",
    privacy: "Todo ocurre en tu PC. No quita marcas invisibles en los píxeles, como SynthID.",
    choose_images: "Elegir imágenes",
    add_images: "Añadir imágenes",
    images: "Imágenes",
    clear_list: "Vaciar lista",
    settings: "Ajustes",
    language: "Idioma",
    theme: "Tema",
    system: "Sistema",
    light: "Claro",
    dark: "Oscuro",
    created_by: "Creado por {}",
    analyzing: "Analizando",
    cleaning: "Limpiando",
    clean: "Limpia",
    failed: "Error",
    no_traces: "Sin rastros",
    traces: ("{} rastro", "{} rastros"),
    photos: ("{} foto", "{} fotos"),
    fields: ("{} campo", "{} campos"),
    clean_button: "Limpiar {}",
    analyzing_left: "Analizando… quedan {}",
    cleaning_left: "Limpiando… quedan {}",
    saved: "{} en la carpeta «ExifRinse»",
    nothing_to_clean: "Nada que limpiar",
    open_folder: "Abrir carpeta",
    neutral_names: "Nombres neutros",
    neutral_names_hint:
        "Guarda las copias como image-001.jpg. El nombre original también da pistas.",
    remove: "Quitar de la lista",
    show_in_folder: "Mostrar en la carpeta",
    show_details: "Ver detalles",
    hide_details: "Ocultar detalles",
    found_in_file: "Encontrado en el archivo",
    removed_from_copy: "Quitado de la copia",
    device: "Dispositivo",
    location: "Ubicación GPS",
    date: "Fecha",
    software: "Software",
    color_profile: "Perfil de color",
    content_credentials: "Credenciales C2PA",
    ai_label: "Etiqueta de IA",
    facebook_id: "ID de Facebook",
    comment: "Comentario",
    text: "Texto",
    thumbnail: "Miniatura",
    trailing_data: "Datos tras la imagen",
    other: "Otros datos",
    note_rotated: "Giro aplicado",
    note_srgb: "Colores convertidos a sRGB",
    note_recompressed: "Recomprimida con calidad {}",
    note_profile_dropped: "Perfil no RGB quitado: los tonos pueden variar un poco",
    note_animation: "Animación: se quitó el giro o el perfil de color sin aplicarlo",
    error_format: "Formato no compatible. Usa JPEG, PNG, WebP o GIF.",
    error_damaged: "El archivo está dañado o incompleto.",
    error_decode: "No se puede abrir la imagen.",
    error_encode: "No se pudo crear la copia.",
    error_not_clean: "La comprobación final encontró metadatos, así que no se guardó nada.",
    error_read: "No se puede leer el archivo: {}",
    error_save: "No se pudo guardar la copia: {}",
};

const PORTUGUESE: Strings = Strings {
    decimal: ",",
    drop_title: "Arraste aqui suas fotos ou pastas",
    drop_subtitle: "Remove localização, dispositivo, datas e etiquetas ocultas",
    drop_here: "Solte para adicionar",
    privacy:
        "Tudo acontece no seu PC. Marcas invisíveis nos pixels, como SynthID, não são removidas.",
    choose_images: "Escolher imagens",
    add_images: "Adicionar imagens",
    images: "Imagens",
    clear_list: "Limpar lista",
    settings: "Configurações",
    language: "Idioma",
    theme: "Tema",
    system: "Sistema",
    light: "Claro",
    dark: "Escuro",
    created_by: "Criado por {}",
    analyzing: "Analisando",
    cleaning: "Limpando",
    clean: "Limpa",
    failed: "Erro",
    no_traces: "Sem rastros",
    traces: ("{} rastro", "{} rastros"),
    photos: ("{} foto", "{} fotos"),
    fields: ("{} campo", "{} campos"),
    clean_button: "Limpar {}",
    analyzing_left: "Analisando… restam {}",
    cleaning_left: "Limpando… restam {}",
    saved: "{} na pasta “ExifRinse”",
    nothing_to_clean: "Nada para limpar",
    open_folder: "Abrir pasta",
    neutral_names: "Nomes neutros",
    neutral_names_hint: "Salva as cópias como image-001.jpg. O nome original também dá pistas.",
    remove: "Remover da lista",
    show_in_folder: "Mostrar na pasta",
    show_details: "Ver detalhes",
    hide_details: "Ocultar detalhes",
    found_in_file: "Encontrado no arquivo",
    removed_from_copy: "Removido da cópia",
    device: "Dispositivo",
    location: "Localização GPS",
    date: "Data",
    software: "Software",
    color_profile: "Perfil de cor",
    content_credentials: "Credenciais C2PA",
    ai_label: "Etiqueta de IA",
    facebook_id: "ID do Facebook",
    comment: "Comentário",
    text: "Texto",
    thumbnail: "Miniatura",
    trailing_data: "Dados após a imagem",
    other: "Outros dados",
    note_rotated: "Rotação aplicada",
    note_srgb: "Cores convertidas para sRGB",
    note_recompressed: "Recomprimida com qualidade {}",
    note_profile_dropped: "Perfil não RGB removido: os tons podem variar um pouco",
    note_animation: "Animação: rotação ou perfil de cor removido sem aplicar",
    error_format: "Formato não compatível. Use JPEG, PNG, WebP ou GIF.",
    error_damaged: "O arquivo está danificado ou incompleto.",
    error_decode: "Não foi possível abrir a imagem.",
    error_encode: "Não foi possível criar a cópia.",
    error_not_clean: "A verificação final ainda encontrou metadados, então nada foi salvo.",
    error_read: "Não foi possível ler o arquivo: {}",
    error_save: "Não foi possível salvar a cópia: {}",
};

const FRENCH: Strings = Strings {
    decimal: ",",
    drop_title: "Déposez ici vos photos ou dossiers",
    drop_subtitle: "Supprime la position, l’appareil, les dates et les étiquettes cachées",
    drop_here: "Déposez pour ajouter",
    privacy: "Tout reste sur votre PC. Les filigranes invisibles dans les pixels, comme SynthID, ne sont pas supprimés.",
    choose_images: "Choisir des images",
    add_images: "Ajouter des images",
    images: "Images",
    clear_list: "Vider la liste",
    settings: "Paramètres",
    language: "Langue",
    theme: "Thème",
    system: "Système",
    light: "Clair",
    dark: "Sombre",
    created_by: "Créé par {}",
    analyzing: "Analyse",
    cleaning: "Nettoyage",
    clean: "Propre",
    failed: "Erreur",
    no_traces: "Aucune trace",
    traces: ("{} trace", "{} traces"),
    photos: ("{} photo", "{} photos"),
    fields: ("{} champ", "{} champs"),
    clean_button: "Nettoyer {}",
    analyzing_left: "Analyse… encore {}",
    cleaning_left: "Nettoyage… encore {}",
    saved: "{} dans le dossier « ExifRinse »",
    nothing_to_clean: "Rien à nettoyer",
    open_folder: "Ouvrir le dossier",
    neutral_names: "Noms neutres",
    neutral_names_hint: "Enregistre les copies sous image-001.jpg. Le nom d’origine donne aussi des indices.",
    remove: "Retirer de la liste",
    show_in_folder: "Afficher dans le dossier",
    show_details: "Voir les détails",
    hide_details: "Masquer les détails",
    found_in_file: "Trouvé dans le fichier",
    removed_from_copy: "Supprimé de la copie",
    device: "Appareil",
    location: "Position GPS",
    date: "Date",
    software: "Logiciel",
    color_profile: "Profil de couleur",
    content_credentials: "Identifiants C2PA",
    ai_label: "Étiquette IA",
    facebook_id: "ID Facebook",
    comment: "Commentaire",
    text: "Texte",
    thumbnail: "Miniature",
    trailing_data: "Données après l’image",
    other: "Autres données",
    note_rotated: "Rotation appliquée",
    note_srgb: "Couleurs converties en sRGB",
    note_recompressed: "Recompressée en qualité {}",
    note_profile_dropped: "Profil non RVB supprimé : les teintes peuvent légèrement varier",
    note_animation: "Animation : rotation ou profil de couleur supprimé sans être appliqué",
    error_format: "Format non pris en charge. Utilisez JPEG, PNG, WebP ou GIF.",
    error_damaged: "Le fichier est endommagé ou incomplet.",
    error_decode: "Impossible d’ouvrir l’image.",
    error_encode: "Impossible de créer la copie.",
    error_not_clean: "La vérification finale a encore trouvé des métadonnées : rien n’a été enregistré.",
    error_read: "Impossible de lire le fichier : {}",
    error_save: "Impossible d’enregistrer la copie : {}",
};

const GERMAN: Strings = Strings {
    decimal: ",",
    drop_title: "Fotos oder Ordner hierher ziehen",
    drop_subtitle: "Entfernt Standort, Gerät, Datum und versteckte Kennzeichnungen",
    drop_here: "Zum Hinzufügen loslassen",
    privacy: "Alles bleibt auf deinem PC. Unsichtbare Wasserzeichen in den Pixeln, etwa SynthID, werden nicht entfernt.",
    choose_images: "Bilder auswählen",
    add_images: "Bilder hinzufügen",
    images: "Bilder",
    clear_list: "Liste leeren",
    settings: "Einstellungen",
    language: "Sprache",
    theme: "Design",
    system: "System",
    light: "Hell",
    dark: "Dunkel",
    created_by: "Erstellt von {}",
    analyzing: "Analyse läuft",
    cleaning: "Wird bereinigt",
    clean: "Sauber",
    failed: "Fehler",
    no_traces: "Keine Spuren",
    traces: ("{} Spur", "{} Spuren"),
    photos: ("{} Foto", "{} Fotos"),
    fields: ("{} Feld", "{} Felder"),
    clean_button: "{} bereinigen",
    analyzing_left: "Analyse… noch {}",
    cleaning_left: "Bereinigung… noch {}",
    saved: "{} im Ordner „ExifRinse“",
    nothing_to_clean: "Nichts zu bereinigen",
    open_folder: "Ordner öffnen",
    neutral_names: "Neutrale Namen",
    neutral_names_hint: "Speichert die Kopien als image-001.jpg. Auch der ursprüngliche Name verrät etwas.",
    remove: "Aus der Liste entfernen",
    show_in_folder: "Im Ordner anzeigen",
    show_details: "Details anzeigen",
    hide_details: "Details ausblenden",
    found_in_file: "In der Datei gefunden",
    removed_from_copy: "Aus der Kopie entfernt",
    device: "Gerät",
    location: "GPS-Standort",
    date: "Datum",
    software: "Software",
    color_profile: "Farbprofil",
    content_credentials: "C2PA-Nachweise",
    ai_label: "KI-Kennzeichnung",
    facebook_id: "Facebook-ID",
    comment: "Kommentar",
    text: "Text",
    thumbnail: "Vorschaubild",
    trailing_data: "Daten nach dem Bild",
    other: "Weitere Daten",
    note_rotated: "Drehung angewendet",
    note_srgb: "Farben in sRGB umgewandelt",
    note_recompressed: "Mit Qualität {} neu komprimiert",
    note_profile_dropped: "Nicht-RGB-Profil entfernt: Farben können leicht abweichen",
    note_animation: "Animation: Drehung oder Farbprofil entfernt, ohne es anzuwenden",
    error_format: "Format nicht unterstützt. Verwende JPEG, PNG, WebP oder GIF.",
    error_damaged: "Die Datei ist beschädigt oder unvollständig.",
    error_decode: "Das Bild kann nicht geöffnet werden.",
    error_encode: "Die Kopie konnte nicht erstellt werden.",
    error_not_clean: "Die Endprüfung hat noch Metadaten gefunden, daher wurde nichts gespeichert.",
    error_read: "Die Datei kann nicht gelesen werden: {}",
    error_save: "Die Kopie konnte nicht gespeichert werden: {}",
};

const ITALIAN: Strings = Strings {
    decimal: ",",
    drop_title: "Trascina qui le tue foto o cartelle",
    drop_subtitle: "Rimuove posizione, dispositivo, date ed etichette nascoste",
    drop_here: "Rilascia per aggiungere",
    privacy: "Tutto resta sul tuo PC. Le filigrane invisibili nei pixel, come SynthID, non vengono rimosse.",
    choose_images: "Scegli immagini",
    add_images: "Aggiungi immagini",
    images: "Immagini",
    clear_list: "Svuota elenco",
    settings: "Impostazioni",
    language: "Lingua",
    theme: "Tema",
    system: "Sistema",
    light: "Chiaro",
    dark: "Scuro",
    created_by: "Creato da {}",
    analyzing: "Analisi",
    cleaning: "Pulizia",
    clean: "Pulita",
    failed: "Errore",
    no_traces: "Nessuna traccia",
    traces: ("{} traccia", "{} tracce"),
    photos: ("{} foto", "{} foto"),
    fields: ("{} campo", "{} campi"),
    clean_button: "Pulisci {}",
    analyzing_left: "Analisi… ancora {}",
    cleaning_left: "Pulizia… ancora {}",
    saved: "{} nella cartella “ExifRinse”",
    nothing_to_clean: "Niente da pulire",
    open_folder: "Apri cartella",
    neutral_names: "Nomi neutri",
    neutral_names_hint: "Salva le copie come image-001.jpg. Anche il nome originale dà indizi.",
    remove: "Rimuovi dall’elenco",
    show_in_folder: "Mostra nella cartella",
    show_details: "Mostra dettagli",
    hide_details: "Nascondi dettagli",
    found_in_file: "Trovato nel file",
    removed_from_copy: "Rimosso dalla copia",
    device: "Dispositivo",
    location: "Posizione GPS",
    date: "Data",
    software: "Software",
    color_profile: "Profilo colore",
    content_credentials: "Credenziali C2PA",
    ai_label: "Etichetta IA",
    facebook_id: "ID Facebook",
    comment: "Commento",
    text: "Testo",
    thumbnail: "Miniatura",
    trailing_data: "Dati dopo l’immagine",
    other: "Altri dati",
    note_rotated: "Rotazione applicata",
    note_srgb: "Colori convertiti in sRGB",
    note_recompressed: "Ricompressa con qualità {}",
    note_profile_dropped: "Profilo non RGB rimosso: i toni possono variare leggermente",
    note_animation: "Animazione: rotazione o profilo colore rimosso senza applicarlo",
    error_format: "Formato non supportato. Usa JPEG, PNG, WebP o GIF.",
    error_damaged: "Il file è danneggiato o incompleto.",
    error_decode: "Impossibile aprire l’immagine.",
    error_encode: "Impossibile creare la copia.",
    error_not_clean: "Il controllo finale ha trovato ancora metadati, quindi non è stato salvato nulla.",
    error_read: "Impossibile leggere il file: {}",
    error_save: "Impossibile salvare la copia: {}",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_locales_are_recognised() {
        assert_eq!(Language::from_code("es-MX"), Some(Language::Spanish));
        assert_eq!(Language::from_code("pt_BR"), Some(Language::Portuguese));
        assert_eq!(Language::from_code("DE"), Some(Language::German));
        assert_eq!(Language::from_code("ja-JP"), None);
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), Some(language));
        }
    }

    #[test]
    fn values_have_a_place_in_every_language() {
        for language in Language::ALL {
            let s = language.strings();
            for text in [
                s.traces.0,
                s.traces.1,
                s.photos.0,
                s.photos.1,
                s.fields.0,
                s.fields.1,
                s.clean_button,
                s.analyzing_left,
                s.cleaning_left,
                s.saved,
                s.created_by,
                s.note_recompressed,
                s.error_read,
                s.error_save,
            ] {
                assert_eq!(text.matches("{}").count(), 1, "{language:?}: {text}");
            }
        }
    }
}
