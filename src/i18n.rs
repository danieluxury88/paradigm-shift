//! Languages: Spanish (the default), English and German. Level texts carry
//! all three in their `.ron` files; the few interface strings live in `ui()`
//! below. A first visit follows the browser's (or system's) language when it
//! is English or German, and Spanish otherwise; a saved choice wins over
//! that. L, or the language button in Settings, cycles it at any time. Also installs the game font, which
//! (unlike Bevy's built-in one) covers accents, umlauts and ß.

use bevy::prelude::*;
use bevy::text::Font;
use serde::{Deserialize, Serialize};

const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/AtkinsonHyperlegible-Regular.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/AtkinsonHyperlegible-Bold.ttf");
const BRAND_FONT: &[u8] = include_bytes!("../assets/fonts/ProtestGuerrilla-Regular.ttf");

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    En,
    De,
    #[default]
    Es,
}

impl Language {
    #[cfg(test)]
    pub const ALL: [Language; 3] = [Language::En, Language::De, Language::Es];

    pub fn next(self) -> Language {
        match self {
            Language::Es => Language::En,
            Language::En => Language::De,
            Language::De => Language::Es,
        }
    }

    /// The language for a BCP 47 tag such as `en-US` or `de_AT.UTF-8`:
    /// English or German when the tag names them, Spanish otherwise.
    pub fn from_tag(tag: &str) -> Language {
        let primary = tag
            .split(['-', '_', '.'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Language::En,
            "de" => Language::De,
            _ => Language::Es,
        }
    }

    /// The player's preferred language on a first visit.
    fn detect() -> Language {
        #[cfg(target_arch = "wasm32")]
        let tag = web_sys::window().and_then(|window| window.navigator().language());
        #[cfg(not(target_arch = "wasm32"))]
        let tag = std::env::var("LANG").ok();
        tag.map_or(Language::Es, |tag| Language::from_tag(&tag))
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::De => "DE",
            Language::Es => "ES",
        }
    }
}

/// A text in every supported language. English is required; a missing German
/// or Spanish text falls back to English (and fails `level::tests`).
#[derive(Debug, Clone, Deserialize)]
pub struct Tr {
    pub en: String,
    #[serde(default)]
    pub de: String,
    #[serde(default)]
    pub es: String,
}

impl Tr {
    pub fn get(&self, language: Language) -> &str {
        let text = match language {
            Language::En => &self.en,
            Language::De => &self.de,
            Language::Es => &self.es,
        };
        if text.is_empty() { &self.en } else { text }
    }

    #[cfg(test)]
    pub fn is_complete(&self) -> bool {
        Language::ALL.iter().all(|&l| match l {
            Language::En => !self.en.is_empty(),
            Language::De => !self.de.is_empty(),
            Language::Es => !self.es.is_empty(),
        })
    }
}

/// Interface strings that are not part of any level.
#[derive(Debug, Clone, Copy)]
pub enum Ui {
    Lens,
    NoRoom,
    ConceptUnlocked,
    Example,
    TryIt,
    NextLevel,
    PlayAgain,
    LanguageKey,
    OutOfLives,
    BackToLevel,
    BackToWorld,
    TryAgain,
    Tagline,
    Start,
    Continue,
    NewGame,
    Level,
    SomeTraveler,
    SomeCity,
    AskName,
    AskNameWhy,
    AskCity,
    AskCityWhy,
    TapToType,
    Confirm,
    Time,
    Best,
    NewRecord,
    Sound,
    Music,
    Effects,
    TestSound,
    Journal,
    JournalHowTo,
    About,
    OptionSelected,
    ValuesFlagged,
    FeedbackLevel,
    Concepts,
    Back,
    Steelman,
    IntroLine,
    LeftControl,
    RightControl,
    JumpControl,
    ShiftControl,
    GadgetControl,
    Sorted,
    TooManyMistakes,
    MistakesLeft,
    Right,
    NotQuite,
    NextItem,
    HalfwayTitle,
    HalfwayText,
    NextRound,
    YourVote,
    VotedAfterHearing,
    VoicesHeard,
    PickAVoice,
    NextVoice,
    GoVote,
    ReadyToVote,
    ListenMore,
    SampleAssembly,
    WordsFound,
    OutOfTime,
    WordsHowTo,
    TimeLeft,
    MoreWorlds,
    Challenge,
    Route,
    RouteHowTo,
    NotReached,
    Play,
    Skip,
    NextSlide,
    Intro1,
    Intro2,
    Intro3,
    Intro4,
    Intro5,
    AimHowTo,
    AimShoot,
    AimAgain,
    AimMiss,
    AimSummary,
    PlaneEmotion,
    PlaneRational,
    PlanesHowTo,
    PlanesSwitch,
    PlanesReady,
    PlanesIntegration,
    PlanesPickStake,
    PlanesPickFact,
    PlanesSummary,
    StarCollected,
    Insights,
    ValuesPicked,
    ValuesRedFlags,
    ValuesNone,
    DevMode,
    DevPrev,
    DevNext,
    DevWin,
    DevKeys,
    Settings,
    Pause,
    Feedback,
    FeedbackBug,
    FeedbackSuggestion,
    FeedbackBugPrompt,
    FeedbackSuggestionPrompt,
    FeedbackPrivacy,
    FeedbackSend,
    FeedbackSending,
    FeedbackSent,
    FeedbackFailed,
    FeedbackTooShort,
    ToTitle,
    On,
    Off,
    BuildsOn,
}

pub fn ui(language: Language, key: Ui) -> &'static str {
    use Language::*;
    match (key, language) {
        (Ui::Lens, En) => "Lens",
        (Ui::Lens, De) => "Linse",
        (Ui::Lens, Es) => "Lente",
        (Ui::NoRoom, En) => "No room here in",
        (Ui::NoRoom, De) => "Hier kein Platz in",
        (Ui::NoRoom, Es) => "No hay sitio aquí en",
        (Ui::ConceptUnlocked, En) => "CONCEPT UNLOCKED",
        (Ui::ConceptUnlocked, De) => "KONZEPT FREIGESCHALTET",
        (Ui::ConceptUnlocked, Es) => "CONCEPTO DESBLOQUEADO",
        (Ui::Example, En) => "Example",
        (Ui::Example, De) => "Beispiel",
        (Ui::Example, Es) => "Ejemplo",
        (Ui::TryIt, En) => "Try it",
        (Ui::TryIt, De) => "Probier es aus",
        (Ui::TryIt, Es) => "Pruébalo",
        (Ui::NextLevel, En) => "next level",
        (Ui::NextLevel, De) => "nächstes Level",
        (Ui::NextLevel, Es) => "siguiente nivel",
        (Ui::PlayAgain, En) => "play again",
        (Ui::PlayAgain, De) => "nochmal spielen",
        (Ui::PlayAgain, Es) => "jugar otra vez",
        (Ui::LanguageKey, En) => "language",
        (Ui::LanguageKey, De) => "Sprache",
        (Ui::LanguageKey, Es) => "idioma",
        (Ui::OutOfLives, En) => "Out of lives",
        (Ui::OutOfLives, De) => "Keine Leben mehr",
        (Ui::OutOfLives, Es) => "Sin vidas",
        (Ui::BackToLevel, En) => "This level starts over.",
        (Ui::BackToLevel, De) => "Dieses Level beginnt von vorn.",
        (Ui::BackToLevel, Es) => "Este nivel empieza de nuevo.",
        (Ui::BackToWorld, En) => "Back to the first level of this world.",
        (Ui::BackToWorld, De) => "Zurück zum ersten Level dieser Welt.",
        (Ui::BackToWorld, Es) => "Vuelves al primer nivel de este mundo.",
        (Ui::TryAgain, En) => "try again",
        (Ui::TryAgain, De) => "nochmal versuchen",
        (Ui::TryAgain, Es) => "intentarlo de nuevo",
        (Ui::Tagline, En) => "The same world, seen through different eyes.",
        (Ui::Tagline, De) => "Dieselbe Welt, mit anderen Augen gesehen.",
        (Ui::Tagline, Es) => "El mismo mundo, visto con otros ojos.",
        (Ui::IntroLine, En) => "Change perspective. Find a way forward.",
        (Ui::IntroLine, De) => "Wechsle die Perspektive. Finde einen Weg.",
        (Ui::IntroLine, Es) => "Cambia de perspectiva. Encuentra el camino.",
        (Ui::Start, En) => "start",
        (Ui::Start, De) => "starten",
        (Ui::Start, Es) => "empezar",
        (Ui::Continue, En) => "continue",
        (Ui::Continue, De) => "weiterspielen",
        (Ui::Continue, Es) => "continuar",
        (Ui::NewGame, En) => "new game",
        (Ui::NewGame, De) => "neues Spiel",
        (Ui::NewGame, Es) => "partida nueva",
        (Ui::Level, En) => "level",
        (Ui::Level, De) => "Level",
        (Ui::Level, Es) => "nivel",
        (Ui::SomeTraveler, En) => "the traveler",
        (Ui::SomeTraveler, De) => "die reisende Person",
        (Ui::SomeTraveler, Es) => "la persona viajera",
        (Ui::SomeCity, En) => "your city",
        (Ui::SomeCity, De) => "deiner Stadt",
        (Ui::SomeCity, Es) => "tu ciudad",
        (Ui::AskName, En) => "What is your name, traveler?",
        (Ui::AskName, De) => "Wie heißt du, reisende Person?",
        (Ui::AskName, Es) => "¿Cómo te llamas, persona viajera?",
        (Ui::AskNameWhy, En) => "The people of these worlds will remember it.",
        (Ui::AskNameWhy, De) => "Die Menschen dieser Welten werden ihn sich merken.",
        (Ui::AskNameWhy, Es) => "La gente de estos mundos lo recordará.",
        (Ui::AskCity, En) => "Which city do you come from?",
        (Ui::AskCity, De) => "Aus welcher Stadt kommst du?",
        (Ui::AskCity, Es) => "¿De qué ciudad vienes?",
        (Ui::AskCityWhy, En) => "The habits on the concept cards will point back to it.",
        (Ui::AskCityWhy, De) => "Die Übungen auf den Konzeptkarten beziehen sich darauf.",
        (Ui::AskCityWhy, Es) => "Los hábitos de las tarjetas de concepto se referirán a ella.",
        (Ui::TapToType, En) => "Click or tap the field below and type your answer.",
        (Ui::TapToType, De) => "Klicke oder tippe auf das Feld und gib deine Antwort ein.",
        (Ui::TapToType, Es) => "Haz clic o toca el campo y escribe tu respuesta.",
        (Ui::Confirm, En) => "confirm",
        (Ui::Confirm, De) => "bestätigen",
        (Ui::Confirm, Es) => "confirmar",
        (Ui::Time, En) => "Time",
        (Ui::Time, De) => "Zeit",
        (Ui::Time, Es) => "Tiempo",
        (Ui::Best, En) => "best",
        (Ui::Best, De) => "Bestzeit",
        (Ui::Best, Es) => "mejor",
        (Ui::NewRecord, En) => "new record!",
        (Ui::NewRecord, De) => "neuer Rekord!",
        (Ui::NewRecord, Es) => "¡nuevo récord!",
        (Ui::Sound, En) => "sound",
        (Ui::Sound, De) => "Ton",
        (Ui::Sound, Es) => "sonido",
        (Ui::Music, En) => "Music",
        (Ui::Music, De) => "Musik",
        (Ui::Music, Es) => "Música",
        (Ui::Effects, En) => "Sound effects",
        (Ui::Effects, De) => "Soundeffekte",
        (Ui::Effects, Es) => "Efectos de sonido",
        (Ui::TestSound, En) => "test sound",
        (Ui::TestSound, De) => "Ton testen",
        (Ui::TestSound, Es) => "probar sonido",
        (Ui::Journal, En) => "journal",
        (Ui::Journal, De) => "Tagebuch",
        (Ui::Journal, Es) => "diario",
        (Ui::JournalHowTo, En) => "Read the current concept or select another below.",
        (Ui::JournalHowTo, De) => "Lies den aktuellen Begriff oder wähle unten einen anderen.",
        (Ui::JournalHowTo, Es) => "Lee el concepto actual o elige otro más abajo.",
        (Ui::About, En) => "About",
        (Ui::About, De) => "Über das Spiel",
        (Ui::About, Es) => "Acerca de",
        (Ui::OptionSelected, En) => "Selected",
        (Ui::OptionSelected, De) => "Gewählt",
        (Ui::OptionSelected, Es) => "Elegida",
        (Ui::ValuesFlagged, En) => "Red flag",
        (Ui::ValuesFlagged, De) => "Warnsignal",
        (Ui::ValuesFlagged, Es) => "Alerta",
        (Ui::FeedbackLevel, En) => "Current level",
        (Ui::FeedbackLevel, De) => "Aktueller Level",
        (Ui::FeedbackLevel, Es) => "Nivel actual",
        (Ui::Concepts, En) => "concepts collected",
        (Ui::Concepts, De) => "gesammelte Konzepte",
        (Ui::Concepts, Es) => "conceptos reunidos",
        (Ui::Back, En) => "back",
        (Ui::Back, De) => "zurück",
        (Ui::Back, Es) => "volver",
        (Ui::Steelman, En) => "Steelman",
        (Ui::Steelman, De) => "Steelman",
        (Ui::Steelman, Es) => "Hombre de acero",
        (Ui::LeftControl, En) => "LEFT",
        (Ui::LeftControl, De) => "LINKS",
        (Ui::LeftControl, Es) => "IZQ.",
        (Ui::RightControl, En) => "RIGHT",
        (Ui::RightControl, De) => "RECHTS",
        (Ui::RightControl, Es) => "DER.",
        (Ui::JumpControl, En) => "JUMP",
        (Ui::JumpControl, De) => "SPRUNG",
        (Ui::JumpControl, Es) => "SALTO",
        (Ui::ShiftControl, En) => "SHIFT",
        (Ui::ShiftControl, De) => "SHIFT",
        (Ui::ShiftControl, Es) => "SHIFT",
        (Ui::GadgetControl, En) => "STEEL",
        (Ui::GadgetControl, De) => "STAHL",
        (Ui::GadgetControl, Es) => "ACERO",
        (Ui::Sorted, En) => "Sorted correctly",
        (Ui::Sorted, De) => "Richtig eingeordnet",
        (Ui::Sorted, Es) => "Bien clasificadas",
        (Ui::TooManyMistakes, En) => {
            "Too many mistakes this round. Read the full context, then try again."
        }
        (Ui::TooManyMistakes, De) => {
            "Zu viele Fehler in dieser Runde. Lies den ganzen Zusammenhang und versuch es noch einmal."
        }
        (Ui::TooManyMistakes, Es) => {
            "Demasiados errores en esta ronda. Lee el contexto completo y vuelve a intentarlo."
        }
        (Ui::MistakesLeft, En) => "mistakes left",
        (Ui::MistakesLeft, De) => "Fehler übrig",
        (Ui::MistakesLeft, Es) => "errores restantes",
        (Ui::Right, En) => "Right.",
        (Ui::Right, De) => "Richtig.",
        (Ui::Right, Es) => "Correcto.",
        (Ui::NotQuite, En) => "Not quite. It is:",
        (Ui::NotQuite, De) => "Nicht ganz. Es ist:",
        (Ui::NotQuite, Es) => "No del todo. Es:",
        (Ui::NextItem, En) => "continue",
        (Ui::NextItem, De) => "weiter",
        (Ui::NextItem, Es) => "seguir",
        (Ui::HalfwayTitle, En) => "A moment to reset",
        (Ui::HalfwayTitle, De) => "Ein Moment zum Durchatmen",
        (Ui::HalfwayTitle, Es) => "Una pausa para mirar de nuevo",
        (Ui::HalfwayText, En) => {
            "You have read the first half. Take a breath, then consider the next messages."
        }
        (Ui::HalfwayText, De) => {
            "Die erste Hälfte ist geschafft. Atme kurz durch und lies dann die nächsten Botschaften."
        }
        (Ui::HalfwayText, Es) => {
            "Ya leíste la primera mitad. Tómate un respiro y luego escucha los siguientes mensajes."
        }
        (Ui::NextRound, En) => "continue to the next round",
        (Ui::NextRound, De) => "weiter zur nächsten Runde",
        (Ui::NextRound, Es) => "seguir a la siguiente ronda",
        (Ui::YourVote, En) => "Your vote",
        (Ui::YourVote, De) => "Deine Stimme",
        (Ui::YourVote, Es) => "Tu voto",
        (Ui::VotedAfterHearing, En) => "Voices heard before voting:",
        (Ui::VotedAfterHearing, De) => "Vor der Abstimmung gehörte Stimmen:",
        (Ui::VotedAfterHearing, Es) => "Voces escuchadas antes de votar:",
        (Ui::VoicesHeard, En) => "Voices heard:",
        (Ui::VoicesHeard, De) => "Gehörte Stimmen:",
        (Ui::VoicesHeard, Es) => "Voces escuchadas:",
        (Ui::PickAVoice, En) => "Choose a person to hear their view, or vote right away.",
        (Ui::PickAVoice, De) => "Wähle eine Person, um ihre Sicht zu hören, oder stimm gleich ab.",
        (Ui::PickAVoice, Es) => "Elige a una persona para escuchar su mirada, o vota ya.",
        (Ui::NextVoice, En) => "next voice",
        (Ui::NextVoice, De) => "nächste Stimme",
        (Ui::NextVoice, Es) => "siguiente voz",
        (Ui::GoVote, En) => "vote",
        (Ui::GoVote, De) => "abstimmen",
        (Ui::GoVote, Es) => "votar",
        (Ui::ReadyToVote, En) => "Are you ready to vote?",
        (Ui::ReadyToVote, De) => "Bist du bereit abzustimmen?",
        (Ui::ReadyToVote, Es) => "¿Estás listo para votar?",
        (Ui::ListenMore, En) => "listen more",
        (Ui::ListenMore, De) => "weiter zuhören",
        (Ui::ListenMore, Es) => "escuchar más",
        (Ui::SampleAssembly, En) => "How a sample assembly voted (sample data, not real results):",
        (Ui::SampleAssembly, De) => {
            "So stimmte eine Beispielversammlung ab (Beispieldaten, keine echten Ergebnisse):"
        }
        (Ui::SampleAssembly, Es) => {
            "Así votó una asamblea de ejemplo (datos de muestra, no resultados reales):"
        }
        (Ui::WordsFound, En) => "Words found",
        (Ui::WordsFound, De) => "Gefundene Wörter",
        (Ui::WordsFound, Es) => "Palabras encontradas",
        (Ui::OutOfTime, En) => "Time is up. The words are still there: try again.",
        (Ui::OutOfTime, De) => "Die Zeit ist um. Die Wörter sind noch da: versuch es noch einmal.",
        (Ui::OutOfTime, Es) => "Se acabó el tiempo. Las palabras siguen ahí: inténtalo de nuevo.",
        (Ui::WordsHowTo, En) => "Touch the first and the last letter of a word, or drag across it.",
        (Ui::WordsHowTo, De) => {
            "Tippe auf den ersten und den letzten Buchstaben eines Wortes oder zieh darüber."
        }
        (Ui::WordsHowTo, Es) => {
            "Toca la primera y la última letra de una palabra, o arrastra por encima."
        }
        (Ui::TimeLeft, En) => "Time left",
        (Ui::TimeLeft, De) => "Restzeit",
        (Ui::TimeLeft, Es) => "Tiempo restante",
        (Ui::Route, En) => "route",
        (Ui::Route, De) => "Route",
        (Ui::Route, Es) => "ruta",
        (Ui::RouteHowTo, En) => "Choose a level you have reached to play it again.",
        (Ui::RouteHowTo, De) => "Wähle ein erreichtes Level, um es noch einmal zu spielen.",
        (Ui::RouteHowTo, Es) => "Elige un nivel al que ya hayas llegado para volver a jugarlo.",
        (Ui::NotReached, En) => "not reached yet",
        (Ui::NotReached, De) => "noch nicht erreicht",
        (Ui::NotReached, Es) => "aún no has llegado",
        (Ui::Play, En) => "play",
        (Ui::Play, De) => "spielen",
        (Ui::Play, Es) => "jugar",
        (Ui::Skip, En) => "skip",
        (Ui::Skip, De) => "überspringen",
        (Ui::Skip, Es) => "saltar",
        (Ui::NextSlide, En) => "next",
        (Ui::NextSlide, De) => "weiter",
        (Ui::NextSlide, Es) => "siguiente",
        (Ui::Intro1, En) => {
            "Everyone sees the world through a paradigm: glasses that decide what looks like solid ground and what looks like empty space."
        }
        (Ui::Intro1, De) => {
            "Jeder Mensch sieht die Welt durch ein Paradigma: eine Brille, die entscheidet, was fester Boden ist und was Leere."
        }
        (Ui::Intro1, Es) => {
            "Cada persona mira el mundo a través de un paradigma: unas gafas que deciden qué parece suelo firme y qué parece vacío."
        }
        (Ui::Intro2, En) => {
            "Here, the same place exists twice. What is a bridge in one view is a chasm in the other."
        }
        (Ui::Intro2, De) => {
            "Hier gibt es denselben Ort zweimal. Was in einem Blick eine Brücke ist, ist im anderen ein Abgrund."
        }
        (Ui::Intro2, Es) => {
            "Aquí, el mismo lugar existe dos veces. Lo que en una mirada es un puente, en la otra es un abismo."
        }
        (Ui::Intro3, En) => {
            "SHIFT changes the view. You will almost always need both to reach the door."
        }
        (Ui::Intro3, De) => {
            "SHIFT wechselt den Blick. Fast immer brauchst du beide, um die Tür zu erreichen."
        }
        (Ui::Intro3, Es) => {
            "SHIFT cambia la mirada. Casi siempre necesitarás las dos para llegar a la puerta."
        }
        (Ui::Intro4, En) => {
            "Each level ends with a concept that has a name, so you can recognise it outside the game too."
        }
        (Ui::Intro4, De) => {
            "Jedes Level endet mit einem Begriff, der einen Namen hat, damit du ihn auch außerhalb des Spiels erkennst."
        }
        (Ui::Intro4, Es) => {
            "Cada nivel termina con un concepto que tiene nombre, para que lo reconozcas también fuera del juego."
        }
        (Ui::Intro5, En) => {
            "Hanover (today in Germany), 1714. Gottfried Wilhelm Leibniz asks: ‘Why is there something rather than nothing?’ Your journey begins with that question."
        }
        (Ui::Intro5, De) => {
            "Hannover (heute in Deutschland), 1714. Gottfried Wilhelm Leibniz fragt: „Warum gibt es überhaupt etwas und nicht vielmehr nichts?“ Deine Reise beginnt mit dieser Frage."
        }
        (Ui::Intro5, Es) => {
            "Hannover (hoy en Alemania), 1714. Gottfried Wilhelm Leibniz pregunta: «¿Por qué hay algo más bien que nada?». Tu viaje comienza con esa pregunta."
        }
        (Ui::AimHowTo, En) => {
            "The pointer sweeps back and forth. Fire when it points toward the green mark: ideas should aim at the good."
        }
        (Ui::AimHowTo, De) => {
            "Der Zeiger schwingt hin und her. Schieß, wenn er auf die grüne Markierung zeigt: Ideen sollen auf das Gute zielen."
        }
        (Ui::AimHowTo, Es) => {
            "El indicador gira de un lado a otro. Dispara cuando apunte a la marca verde: las ideas deben orientarse hacia el bien."
        }
        (Ui::AimShoot, En) => "FIRE · Space / tap",
        (Ui::AimShoot, De) => "FEUERN · Leertaste / tippen",
        (Ui::AimShoot, Es) => "DISPARAR · Espacio / tocar",
        (Ui::AimAgain, En) => "Try again · R / tap",
        (Ui::AimAgain, De) => "Nochmal · R / tippen",
        (Ui::AimAgain, Es) => "Intentar de nuevo · R / tocar",
        (Ui::AimMiss, En) => "The shot missed. Let the pointer turn and try again.",
        (Ui::AimMiss, De) => {
            "Der Schuss ging vorbei. Lass den Zeiger weiterdrehen und versuch es erneut."
        }
        (Ui::AimMiss, Es) => "El disparo falló. Deja que el indicador gire e inténtalo otra vez.",
        (Ui::AimSummary, En) => "You aimed your shot toward the good.",
        (Ui::AimSummary, De) => "Du hast deinen Schuss auf das Gute ausgerichtet.",
        (Ui::AimSummary, Es) => "Orientaste tu disparo hacia el bien.",
        (Ui::PlaneEmotion, En) => "Emotional plane · who is affected?",
        (Ui::PlaneEmotion, De) => "Emotionale Ebene · wer ist betroffen?",
        (Ui::PlaneEmotion, Es) => "Plano emocional · ¿a quién afecta?",
        (Ui::PlaneRational, En) => "Rational plane · what do the reasons show?",
        (Ui::PlaneRational, De) => "Rationale Ebene · was zeigen die Gründe?",
        (Ui::PlaneRational, Es) => "Plano racional · ¿qué muestran las razones?",
        (Ui::PlanesHowTo, En) => {
            "Switch between the person's concern and the evidence, then tell the stake apart from the fact you can check."
        }
        (Ui::PlanesHowTo, De) => {
            "Wechsle zwischen dem Anliegen der Person und den Belegen, und unterscheide dann, was auf dem Spiel steht, von dem, was sich prüfen lässt."
        }
        (Ui::PlanesHowTo, Es) => {
            "Alterna entre la preocupación de la persona y las pruebas, y distingue luego lo que está en juego de lo que puedes comprobar."
        }
        (Ui::PlanesSwitch, En) => "SHIFT · change plane",
        (Ui::PlanesSwitch, De) => "SHIFT · Ebene wechseln",
        (Ui::PlanesSwitch, Es) => "SHIFT · cambiar de plano",
        (Ui::PlanesPickStake, En) => "Which of these tells a person's stake?",
        (Ui::PlanesPickStake, De) => {
            "Welche dieser Aussagen erzählt, was für einen Menschen auf dem Spiel steht?"
        }
        (Ui::PlanesPickStake, Es) => {
            "¿Cuál de estas frases cuenta lo que está en juego para una persona?"
        }
        (Ui::PlanesPickFact, En) => "And which is a fact you could check?",
        (Ui::PlanesPickFact, De) => "Und welche ist eine Tatsache, die sich prüfen lässt?",
        (Ui::PlanesPickFact, Es) => "¿Y cuál es un dato que puedes comprobar?",
        (Ui::PlanesReady, En) => "I listened and checked · continue",
        (Ui::PlanesReady, De) => "Gehört und geprüft · weiter",
        (Ui::PlanesReady, Es) => "Escuché y comprobé · continuar",
        (Ui::PlanesIntegration, En) => "Keep both in view",
        (Ui::PlanesIntegration, De) => "Beides im Blick behalten",
        (Ui::PlanesIntegration, Es) => "Ten ambos planos presentes",
        (Ui::PlanesSummary, En) => {
            "You heard the concern, checked the reasons and told the stake apart from the fact before deciding."
        }
        (Ui::PlanesSummary, De) => {
            "Du hast das Anliegen gehört, die Gründe geprüft und das, was auf dem Spiel steht, von den überprüfbaren Fakten unterschieden."
        }
        (Ui::PlanesSummary, Es) => {
            "Escuchaste la preocupación, comprobaste las razones y distinguiste lo que estaba en juego de lo que se puede verificar."
        }
        (Ui::StarCollected, En) => "Insight fragment collected",
        (Ui::StarCollected, De) => "Erkenntnisfragment gesammelt",
        (Ui::StarCollected, Es) => "Fragmento de conocimiento reunido",
        (Ui::Insights, En) => "insight fragments",
        (Ui::Insights, De) => "Erkenntnisfragmente",
        (Ui::Insights, Es) => "fragmentos de conocimiento",
        (Ui::ValuesPicked, En) => "Desirable traits selected",
        (Ui::ValuesPicked, De) => "Gewünschte Eigenschaften",
        (Ui::ValuesPicked, Es) => "Cualidades deseables elegidas",
        (Ui::ValuesRedFlags, En) => "Red flags touched",
        (Ui::ValuesRedFlags, De) => "Berührte Warnsignale",
        (Ui::ValuesRedFlags, Es) => "Señales de alerta tocadas",
        (Ui::ValuesNone, En) => "None this time",
        (Ui::ValuesNone, De) => "Diesmal keine",
        (Ui::ValuesNone, Es) => "Ninguna esta vez",
        (Ui::DevMode, En) => "DEV",
        (Ui::DevMode, De) => "DEV",
        (Ui::DevMode, Es) => "DEV",
        (Ui::DevPrev, En) => "‹ prev",
        (Ui::DevPrev, De) => "‹ zurück",
        (Ui::DevPrev, Es) => "‹ anterior",
        (Ui::DevNext, En) => "next ›",
        (Ui::DevNext, De) => "weiter ›",
        (Ui::DevNext, Es) => "siguiente ›",
        (Ui::DevWin, En) => "win",
        (Ui::DevWin, De) => "lösen",
        (Ui::DevWin, Es) => "superar",
        (Ui::DevKeys, En) => "F2 dev mode · [ ] change level · N wins it",
        (Ui::DevKeys, De) => "F2 Entwicklermodus · [ ] Level wechseln · N löst es",
        (Ui::DevKeys, Es) => "F2 modo desarrollo · [ ] cambia de nivel · N lo supera",
        (Ui::Settings, En) => "settings",
        (Ui::Settings, De) => "Einstellungen",
        (Ui::Settings, Es) => "ajustes",
        (Ui::Pause, En) => "pause",
        (Ui::Pause, De) => "Pause",
        (Ui::Pause, Es) => "pausa",
        (Ui::Feedback, En) => "Game feedback",
        (Ui::Feedback, De) => "Feedback zum Spiel",
        (Ui::Feedback, Es) => "Comentarios sobre el juego",
        (Ui::FeedbackBug, En) => "Bug",
        (Ui::FeedbackBug, De) => "Fehler",
        (Ui::FeedbackBug, Es) => "Error",
        (Ui::FeedbackSuggestion, En) => "Idea or suggestion",
        (Ui::FeedbackSuggestion, De) => "Idee oder Vorschlag",
        (Ui::FeedbackSuggestion, Es) => "Idea o sugerencia",
        (Ui::FeedbackBugPrompt, En) => "What happened and what did you expect?",
        (Ui::FeedbackBugPrompt, De) => "Was ist passiert und was hast du erwartet?",
        (Ui::FeedbackBugPrompt, Es) => "¿Qué pasó y qué esperabas que ocurriera?",
        (Ui::FeedbackSuggestionPrompt, En) => {
            "Share tips, concepts, mechanics or challenges for the next version."
        }
        (Ui::FeedbackSuggestionPrompt, De) => {
            "Teile Tipps, Konzepte, Spielmechaniken oder Herausforderungen für die nächste Version."
        }
        (Ui::FeedbackSuggestionPrompt, Es) => {
            "Comparte consejos, conceptos, mecánicas o retos para la próxima versión."
        }
        (Ui::FeedbackPrivacy, En) => {
            "No name or email. Up to 2,000 characters; leave out personal details."
        }
        (Ui::FeedbackPrivacy, De) => {
            "Kein Name oder E-Mail. Bis zu 2.000 Zeichen; keine persönlichen Angaben."
        }
        (Ui::FeedbackPrivacy, Es) => {
            "Sin nombre ni correo. Hasta 2.000 caracteres; evita datos personales."
        }
        (Ui::FeedbackSend, En) => "Send",
        (Ui::FeedbackSend, De) => "Senden",
        (Ui::FeedbackSend, Es) => "Enviar",
        (Ui::FeedbackSending, En) => "Sending…",
        (Ui::FeedbackSending, De) => "Wird gesendet…",
        (Ui::FeedbackSending, Es) => "Enviando…",
        (Ui::FeedbackSent, En) => "Thanks. Your feedback was sent.",
        (Ui::FeedbackSent, De) => "Danke. Dein Feedback wurde gesendet.",
        (Ui::FeedbackSent, Es) => "Gracias. Se envió tu comentario.",
        (Ui::FeedbackFailed, En) => "Could not send. Please try again later.",
        (Ui::FeedbackFailed, De) => "Senden fehlgeschlagen. Bitte später erneut versuchen.",
        (Ui::FeedbackFailed, Es) => "No se pudo enviar. Inténtalo más tarde.",
        (Ui::FeedbackTooShort, En) => "Write at least a few words first.",
        (Ui::FeedbackTooShort, De) => "Schreib zuerst ein paar Wörter.",
        (Ui::FeedbackTooShort, Es) => "Escribe unas palabras antes de enviar.",
        (Ui::ToTitle, En) => "title screen",
        (Ui::ToTitle, De) => "Titelbildschirm",
        (Ui::ToTitle, Es) => "menú principal",
        (Ui::On, En) => "on",
        (Ui::On, De) => "an",
        (Ui::On, Es) => "activado",
        (Ui::Off, En) => "off",
        (Ui::Off, De) => "aus",
        (Ui::Off, Es) => "desactivado",
        (Ui::BuildsOn, En) => "Builds on",
        (Ui::BuildsOn, De) => "Baut auf",
        (Ui::BuildsOn, Es) => "Se apoya en",
        (Ui::Challenge, En) => "Challenge",
        (Ui::Challenge, De) => "Herausforderung",
        (Ui::Challenge, Es) => "Reto",
        (Ui::MoreWorlds, En) => {
            "The three worlds end here, and the question travels with you: before your next vote, whose voice will you seek out first?"
        }
        (Ui::MoreWorlds, De) => {
            "Hier enden die drei Welten, und die Frage reist mit dir: Wessen Stimme suchst du vor deiner nächsten Abstimmung zuerst?"
        }
        (Ui::MoreWorlds, Es) => {
            "Aquí terminan los tres mundos, y la pregunta viaja contigo: ¿qué voz buscarás primero antes de tu próximo voto?"
        }
    }
}

/// The bold face for titles. The regular face replaces Bevy's default font,
/// so every text without an explicit font already uses it.
#[derive(Resource)]
pub struct Fonts {
    pub bold: Handle<Font>,
    pub brand: Handle<Font>,
}

pub struct I18nPlugin;

impl Plugin for I18nPlugin {
    fn build(&self, app: &mut App) {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        fonts
            .insert(AssetId::default(), Font::from_bytes(FONT_REGULAR.to_vec()))
            .expect("the default font slot accepts a font");
        let bold = fonts.add(Font::from_bytes(FONT_BOLD.to_vec()));

        let brand = fonts.add(Font::from_bytes(BRAND_FONT.to_vec()));

        app.insert_resource(Fonts { bold, brand })
            // The save, loaded later by `SavePlugin`, replaces this.
            .insert_resource(Language::detect())
            // While typing an answer, L is just a letter.
            .add_systems(
                Update,
                cycle_language.run_if(not(in_state(crate::AppState::Prompt))),
            );
    }
}

fn cycle_language(keys: Res<ButtonInput<KeyCode>>, mut language: ResMut<Language>) {
    if keys.just_pressed(KeyCode::KeyL) {
        *language = language.next();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_tags_pick_english_or_german_and_default_to_spanish() {
        assert_eq!(Language::from_tag("en-US"), Language::En);
        assert_eq!(Language::from_tag("de_AT.UTF-8"), Language::De);
        assert_eq!(Language::from_tag("es-MX"), Language::Es);
        assert_eq!(Language::from_tag("fr-FR"), Language::Es);
        assert_eq!(Language::from_tag(""), Language::Es);
    }

    #[test]
    fn missing_translation_falls_back_to_english() {
        let text = Tr {
            en: "Hello".into(),
            de: String::new(),
            es: "Hola".into(),
        };
        assert_eq!(text.get(Language::De), "Hello");
        assert_eq!(text.get(Language::Es), "Hola");
        assert!(!text.is_complete());
    }
}
