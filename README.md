# Laravel Rust ile Hello World

Her şey her şeyin rust ile yeniden yazılmaya başlaması ile başladı :) Bu sefer de Laravel framwork'ün kültürü rust ile yeniden yazılmaya çalışılıyor. İlk etapta konu ile ilgili şunları söyleyebiliriz;

- Template uygulama [şurada](https://github.com/laravel/rust)
- Framework çekirdeği ise [burada](https://github.com/laravel/rust-framework) yayınlanıyor. Dolayısıyla oluşturacağımız hello world uygulamasının `cargo.toml` dosyasında `laravel-rust` küfesine bir bağımlılık ekleniyor. Bu bağımlılığın hazır olarak gelen feature'ları da var. Örneğin `database-sqlite`, `redis` ve `sqs` gibi.
- Altyapıda Axum ve Tokio küfeleri kulanılıyor. Çalışma bunlar üzere PHP Laravel'den alışkın olunan ergonomiyi ekliyor.
- Şu an beta aşamasında bir proje olduğunu hatırlatalım ve hatta bu satırları yazarken [Go](https://laravel.com/blog/introducing-laravel-for-go) sürümü bile var.

Teknik olarak öne çıkan yanları da var elbette;

- Her şeyden önce rust'ın katı derleme ve bellek güvenliği kurallarını uyguluyor.
- Sadece `#[model]` makrosu ile işaretlenmiş düz bir struct ORM modeli haline gelebiliyor. Sütunlar tip güvenli olacağından örneğin bir `i32` sütununa string atamaya çalıştığınızda derleme zamanı hatası almamız çok olası.
- Doğrulama *(validation)* işlemi de aslında bir tip olarak tanımlanabiliyor. Form'dan gelen bir veriyi temsil eden struct'ı `#[validate(anyone)]` attribute'u ile işaretleyerek doğrulama kontrollerine sokabiliriz. Alanları da validate attribute'u ile işaretleyerek gerekli doğrulama kurallarını uygulatabiliriz.
- Kalıcı workflow'lar kullanabiliyoruz. Örneğin yeni bir aboneye hoş geldin e-postası göndermek, bir adım için 5 gün beklemek, herhangi bir koşul gerçekleştiğinde başka bir adımı tetiklemek gibi takvime dayalı işleri asenkron modda yürütebiliyoruz. Bunlar kaşıcı olarak da saklanıyorlar.

Tabii projenin öne çıkan detayı AI tabanlı geliştirilmesi ve template' in de ajanlar yetkinliklerini kullanacak şekilde donatılması *(CLAUDE, AGENTS ve SKILL dokümanlarına dikkat)*

Adettendir işe bir hello world uygulaması ile işe başlamakta yarar var. Yürüyen iskeleti *(Walking Skeleton)* bir görelim.

## Adımlarım

Her şeyden önce Windows 11 tabanlı bir sistemde çalıştığımı ifade edeyim. Ortamımda rust, node ve git kurulu durumda.

1. Öncelikle laravel cli'yi yüklemek gerekiyor.

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
irm https://laravel.com/install.ps1 | iex
```

1. Laravel cli yüklendikten sonra yeni bir proje oluşturuyoruz.

```bash
laravel new hello-world --rust
```

![laravel hello 00](./docs/images/laravel_hello_00.png)

1. Veritabanını ayarlayalım

Laravel ilk kurulumda otomatik olarak postgresql kullanacak şekilde ayarlanıyor. Ben daha hafif bir veritabanı olan SQLite kullanmayı tercih ediyorum. Bunun için iki yerde değişiklik yapmak lazım. Birisi `cargo.toml` dosyasındaki `database-postgres` küfesini `database-sqlite` ile değiştirmek, diğeri ise `.env` dosyasındaki ilgili değerleri ayarlamak.

```toml
[dependencies]
laravel-rust = { version = "0.2", features = ["database-sqlite", "redis", "sqs"] }
```

ve `.env` dosyasındaki ayarları SQLite kullanacak şekilde değiştirmek gerekiyor.

```env
# DB_CONNECTION=postgres
# DATABASE_URL=postgres://postgres@127.0.0.1/laravel
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Dolayısıyla artık uygulamanın kendisi `storage/app/database.sqlite` dosyasını kullanacak şekilde ayarlanmış oluyor.

1. Migration

Artık veritabanı ayarlarımız SQLite olacak şekilde yapıldığına göre, migration işlemlerini gerçekleştirebiliriz. Komut oldukça basit. Proje klasöründe aşağıdaki terminal komutunu çalıştırmak yeterli.

```bash
# hello-world proje klasöründeyken
laravel migrate
```

![laravel hello 01](./docs/images/laravel_hello_01.png)

Migration işlemi otomatik olarak users, cache, jobs ve diğer gerekli tabloları oluşturur. Laravel özünde web uygulamaları için gerekli olan temel birçok işlev barındırır. Scheduler, auth, queue ve cache gibi. Dolayısıyla bunlarla ilgili tablolarda da otomatik olarak üretilmiş olur.

1. Uygulamayı çalıştırma

Artık veritabanı ayarlarımız ve migration işlemlerimiz tamamlandığına göre, uygulamayı çalıştırabiliriz. Proje klasöründe aşağıdaki terminal komutunu ile uygulamayı development modunda çalıştırabiliriz.

```bash
laravel dev
```

Bu komut uygulamayı başlatır ve `http://127.0.0.1:8000` adresinden erişilebilir hale gelir. Sırasıyla şunları denemekte yarar var.

Tarayıcıda `http://127.0.0.1:8000` adresini açmak ve etkileyici ascii şovunu izlemek

![laravel hello 02](./docs/images/laravel_hello_02.png)

`/up` adresi ile health check yapmak ve uygulamanın durumunu kontrol etmek

![laravel hello 03](./docs/images/laravel_hello_03.png)

`/api/version` ile de JSON formatında uygulamanın versiyon bilgisini almak.

![laravel hello 04](./docs/images/laravel_hello_04.png)

Birde yeni bir terminal penceresi açıp yine proje klasöründeyken şu komutu deneyelim.

```bash
laravel route:list
```

![laravel hello 05](./docs/images/laravel_hello_05.png)

---

## Milyon Dolarlık Hata

Şaka şaka... O kadar değil. Tabii günümüz aceleciliği sebebiyle yukarıdaki değişiklikler sonrası hemen kodları repoya pushladım. Proje şablonu CI hattı için bir akışla birlikte geliyor *(Bakınız [`.github/workflows/ci.yml`](.github/workflows/ci.yml))* Ancak CI hattında çalışan bir test ilk adımda patlayı verdi. Bunun sebebi, CI ortamında SQLite veritabanı dosyasının bulunmaması ve dolayısıyla migration işleminin başarısız olmasıydı. O yüzden YAML dosyasında bir değişiklik yapmam gerekti.

![laravel hello 06](./docs/images/laravel_hello_06.png)

Bu durumda yerel ortamda SQLite veritabanı ile remote' ta ise Postgresql ile devam edebiliriz diye düşündüm ki bu oldukça mantıklı bir yaklaşım. O yüzden `cargo.toml` dosyasında `database-postgres` özelliğini tekrar ekledim. Tabii local'de postgresql ile test etmek de mümkün. Hemen docker üzerinde ayağa kaldırıp kullanabiliriz *(Yoksa Postgresql'e doğru mu gidiyoruz?)*

```bash
# Docker üzerinde Postgresql servisini ayağa kaldıralım
# 5432'yi kullanan başka bir container' ım olduğu için değiştirdim
docker run --name seyir-pg -e POSTGRES_PASSWORD=password -e POSTGRES_DB=laravel -p 5435:5432 -d postgres:18-alpine
# Environment değişkenlerini ayarlayalım
set DATABASE_URL=postgres://postgres:password@127.0.0.1:5435/laravel
# Testleri tekrar başlatalım
cargo test
# Environment'i eski haline getirelim
set DATABASE_URL=
```

![laravel hello 07](./docs/images/laravel_hello_07.png)

---

## Yeni Bir Migration

Projeye "Okurun Seyir Defteri" adını verdim. Kısaca satır aralarını çizdiğim kitaplardan çeşitli notları basitçe yöneteceğimi bir uygulama. Büyük ihtimalle kullanmayacağım ama Laravel Rust için iyi bir örnek teşkil edeceğini düşünüyorum. Önce migration dosyasını oluşturalım.

```bash
laravel make:migration create_books_table
```

Bunun üzerine `database/migrations` klasöründe zaman damgalı bir migration dosyası oluşacaktır *(`2026_12_08_200134_create_books_table.rs` gibi mesela)*. Bu dosyayı açıp `books` tablosunun şemasını tanımlayabiliriz. Pek tabii bu bir Rust dosyası.

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.string("title");
            table.string("author");
            table.date("discussed_on");
            table.text("notes").nullable();
            table.timestamps();
        })
        .await
}
```

Artık migration planını çalıştırıp durumunu kontrol edebiliriz.

```bash
laravel migrate
laravel migrate:status
```

![laravel hello 08](./docs/images/laravel_hello_08.png)

---

## Model Yapısının Eklenmesi

`books` tablosuna karşılık gelecek model yağısını oluşturmak için `models` klasörüne *(ki hazır olarak gelir)* bir struct ekleyip `#[model]` direktifi ile işaretlemek yeterli olacaktır.

```rust
use laravel::model::Model;

#[model(table = "books")]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub discussed_on: chrono::NaiveDate,
    pub notes: Option<String>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
```

, yeterli olacaktır derken rust'ın modüle yapısı gereği bunu models klasöründeki `mod.rs` dosyasına eklemeyi unutmamak gerekir. Örneğin:

```rust
mod book;
mod user;

pub use book::Book;
pub use user::{User, UserFactory};
```

Tablo adı struct adından türetilir. Yani Book -> books şeklinde değerlendirilir. SQL'deki date sütunu Rust'ta `civil::Date` olarak karşılanır. NULL olabilen sütunlar `Option<T>` türü ile yazılır. `#[model]` makrosu serileştirme işini kendisi üstlenir, bu yüzden modeli doğrudan React'e prop olarak gönderebiliriz.

## Tohumları Ekelim *(Seeder)*

Projeye örnek veriler eklemek için seeder dosyalarını kullanabiliriz. Bunlar `database/seeders/` klasörüde kümelenebilirler. Örneğin birkaç kitapla ilgili veri girişi için buraya `books.rs` dosyasını ekleyebiliriz. Seeder dosyaları async fonksiyonlar olarak tanımlanır ve `#[seeder]` makrosu ile işaretlenirler.

```bash
use laravel::db::seeder;
use laravel::model::create;
use laravel::time::civil;

use crate::models::Book;

#[seeder]
pub async fn books() -> laravel::Result<()> {
    create!([
        Book {
            title: "Tutunamayanlar",
            author: "Oğuz Atay",
            discussed_on: civil::date(2026, 9, 12)
        },
        Book {
            title: "İnce Memed",
            author: "Yaşar Kemal",
            discussed_on: civil::date(2026, 11, 14),
            notes: "Çukurova betimlemeleri uzun uzun konuşuldu.",
        },
    ])
    .await?;

    Ok(())
}
```

Burası da bir rust modülü olduğu için `mod.rs` dosyasına seed fonksiyonunu eklemeyi unutmamak gerekiyor.

```rust
mod books;

pub use books::books;
```

`create` makrosu ile ilgili önemli bir detayı da vurgulayalım. Bu makro zorunlu alanları derleme zamanında denetler. Yani bir kaydı oluştururken gerekli alanlardan herhangi biri eksikse derleme hatası alırsınız. Bu sayede veritabanına eksik veri gitmesini önlemiş olursunuz. Denemek için herhangi bir veri satırındaki author alanını yorum satırı yapalım ve projeyi derleyelim.

```bash
cargo build
```

![laravel hello 09](./docs/images/laravel_hello_09.png)

Satırı düzeltip devam edebiliriz. Şimdi seed işlemini nasıl işleteceğimize bakalım. Bu arada migration planını çalıştırmayı unuttuysak burada hata almamız muhtemeldir.

```bash
# proje klasöründeyken
laravel db:seed books
```

![laravel hello 10](./docs/images/laravel_hello_10.png)

---

## Handler, route ve React sayfasının Geliştirilmesi

Kitaplarla ilgili başlangıç sayfasına gelindiğinde *(yani index diyelim)* bu işi ele alacak handler veri yapısını yazarak işe başlıyoruz. Yeri hazır; `src/http/handlers` altına `books.rs` ismiyle kaydedebiliriz.

```rust
use laravel::inertia::{self, Page, props};

use crate::models::Book;

pub async fn index() -> laravel::Result<Page> {
    let books = Book::query().order_by(Book::discussed_on.desc()).get().await?;

    Ok(inertia::render("Books/Index", props! { books }))
}

```

Ardından `src/routes/web.rs` dosyasına gelip kitapların için bir route tanımı ekleyeceğiz.

```rust
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{books, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("books", books::index); // Burayı ekledik, diğerleri vardı.

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
```

Dolayısıyla `/books` URL'sine gidildiğinde `books::index` handler'ı çalışacak ve kitapların listelendiği sayfa render edilecektir. Render edilecek react sayfasını da `resources/js/Pages/Books/Index.jsx` olarak oluşturmalıyız.

```tsx
import { Head, usePage } from '@inertiajs/react';

type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
};

export default function Index({ books }: { books: Book[] }) {
    const { name } = usePage<{ name: string }>().props;

    return (
        <>
            <Head title="Kitaplar" />
            <main>
                <h1>{name}</h1>
                <ul>
                    {books.map((book) => (
                        <li key={book.id}>
                            <p>{book.title}</p>
                            <p>
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                            </p>
                            {book.notes && <p>{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
```

Şimdi uygulamamızı yerelde çalıştıralım ve `localhost:8000/books` adresine giderek kitapların listelendiği sayfayı görüntüleyelim. Hatta ayrı bir terminal açıp `route:list` çıktısına da bir bakalım.

```bash
# Çalıştırmak için
laravel dev

# Route listesini görmek için (Ayrı bir terminalden)
laravel route:list
```

![laravel hello 11 books route](./docs/images/laravel_hello_11.png)

Tasarıma aldırmayın, kolayca css giyidirp daha janjanlı bir hale getirebiliriz veya ajandan rica edebiliriz :D Benim gibi frontend bilmezler için yeterli olacaktır.

---

## Titizlik

Laravel' in Rust ekosistemi ile buluşması birçok katı kuralı da beraberinde getiriyor. Hazır şablonda kodun formatlı yazılması bile CI hattında yer alan varsayılan adımlar arasında. Bu nedenle bazı sorunlar yaşamadım değil. Örneğin rust tarafındaki kod formatının bozuk olması sebebiyle aşağıdaki hatayı aldım.

![laravel hello 12 rust format error](./docs/images/laravel_hello_12.png)

Ve hatta bunu düzelttikten sonra react tarafı için de benzer bir tanesini.

![laravel hello 13 react error](./docs/images/laravel_hello_13.png)

Bu nedenle release çıkmadan önce local ortamda da formatlama işlemlerini çalıştırmakta yarar olabilir. IDE destekliyorsa sorun yok zaten.

```bash
# Proje klasöründeyken (Bunlar zaten CI tarafının yapacağı kontroller)
# Local ortamda da çalıştırmakta fayda var
cargo fmt
cargo clippy --all-targets -- -D warnings
npm run types:check
# format düzenlemesini de kontrole dahil edebiliriz
npm run check:fix
```

---
