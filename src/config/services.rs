use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct DictationSettings {
    /// API anahtarı yokken sesli notları sahte bir metinle çevirmesini söyleye flag.
    /// true ise sahte metin kullanılır, false ise gerçek API çağrısı yapılır.
    #[env("DICTATION_FAKE", default = false)]
    pub fake: bool,
}
