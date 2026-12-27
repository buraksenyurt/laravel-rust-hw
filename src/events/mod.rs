use laravel::event::Event;

// Uygulamayı sadece ben kullandığım için public bir kanal üzerinden yayınlıyorum
// Üyelik merkezli bir sistem olsaydı, her kullanıcının kendi özel kanalı olurdu.
#[derive(Event)]
#[event(broadcast(public = "dictations"))]
pub struct DictationProcessed {
    pub succeeded: bool,
    pub book_id: i64,
    pub book_title: String,
}
