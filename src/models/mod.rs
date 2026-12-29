mod book;
mod dictation;
mod quote;
mod user;

pub use book::{Book, BookFactory};
pub use dictation::{Dictation, DictationFactory};
pub use quote::{Quote, QuoteFactory};
pub use user::{User, UserFactory};
