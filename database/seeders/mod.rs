mod books;
pub use books::books;
mod demo;
pub use demo::demo;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Can Cey Rambo",
        email: "can.cey.rambo@example.com",
    })
    .await?;

    books().await?;

    Ok(())
}
