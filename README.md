# Laravel Rust ile Hello World

Her şey her şeyin rust ile yeniden yazılmaya başlaması ile başladı :) Bu sefer de Laravel framework'ün kültürü rust ile yeniden yazılmaya çalışılıyor. İlk etapta konu ile ilgili şunları söyleyebiliriz;

- Template uygulama [şurada](https://github.com/laravel/rust)
- Framework çekirdeği ise [burada](https://github.com/laravel/rust-framework) yayınlanıyor. Dolayısıyla oluşturacağımız hello world uygulamasının `cargo.toml` dosyasında `laravel-rust` küfesine bir bağımlılık ekleniyor. Bu bağımlılığın hazır olarak gelen feature'ları da var. Örneğin `database-sqlite`, `redis` ve `sqs` gibi.
- Altyapıda Axum ve Tokio küfeleri kullanılıyor. Çalışma bunlar üzere PHP Laravel'den alışkın olunan ergonomiyi ekliyor.
- Şu an beta aşamasında bir proje olduğunu hatırlatalım ve hatta bu satırları yazarken [Go](https://laravel.com/blog/introducing-laravel-for-go) sürümü bile var.

Teknik olarak öne çıkan yanları da var elbette;

- Her şeyden önce rust'ın katı derleme ve bellek güvenliği kurallarını uyguluyor.
- Sadece `#[model]` makrosu ile işaretlenmiş düz bir struct ORM modeli haline gelebiliyor. Sütunlar tip güvenli olacağından örneğin bir `i32` sütununa string atamaya çalıştığınızda derleme zamanı hatası almamız çok olası.
- Doğrulama *(validation)* işlemi de aslında bir tip olarak tanımlanabiliyor. Form'dan gelen veriyi temsil eden struct'ın alanlarını `#[validate(...)]` attribute'u ile işaretleyerek doğrulama kurallarını uygulatabiliriz. Struct'ın üzerindeki `#[validate(anyone)]` ise doğrulamayı açmıyor, formu kimin gönderebileceğini söylüyor. Bu bildirim zorunlu ve yazılmazsa kod derlenmiyor.
- Kalıcı workflow'lar kullanabiliyoruz. Örneğin yeni bir aboneye hoş geldin e-postası göndermek, bir adım için 5 gün beklemek, herhangi bir koşul gerçekleştiğinde başka bir adımı tetiklemek gibi takvime dayalı işleri asenkron modda yürütebiliyoruz. Bunlar kalıcı olarak da saklanıyorlar.

Tabii projenin öne çıkan detayı AI tabanlı geliştirilmesi ve template' in de ajanlar yetkinliklerini kullanacak şekilde donatılması *(CLAUDE, AGENTS ve SKILL dokümanlarına dikkat)*

Adettendir işe bir hello world uygulaması ile işe başlamakta yarar var. Yürüyen iskeleti *(Walking Skeleton)* bir görelim.

## Adımlarım

Her şeyden önce Windows 11 tabanlı bir sistemde çalıştığımı ifade edeyim. Ortamımda rust, node ve git kurulu durumda.

1. Öncelikle laravel cli'yi yüklemek gerekiyor.

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
irm https://laravel.com/install.ps1 | iex
```

2. Laravel cli yüklendikten sonra yeni bir proje oluşturuyoruz.

```bash
laravel new hello-world --rust
```

![laravel hello 00](./docs/images/laravel_hello_00.png)

3. Veritabanını ayarlayalım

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

4. Migration

Artık veritabanı ayarlarımız SQLite olacak şekilde yapıldığına göre, migration işlemlerini gerçekleştirebiliriz. Komut oldukça basit. Proje klasöründe aşağıdaki terminal komutunu çalıştırmak yeterli.

```bash
# hello-world proje klasöründeyken
laravel migrate
```

![laravel hello 01](./docs/images/laravel_hello_01.png)

Migration işlemi otomatik olarak users, cache, jobs ve diğer gerekli tabloları oluşturur. Laravel özünde web uygulamaları için gerekli olan temel birçok işlev barındırır. Scheduler, auth, queue ve cache gibi. Dolayısıyla bunlarla ilgili tablolarda da otomatik olarak üretilmiş olur.

5. Uygulamayı çalıştırma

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

Şaka şaka... O kadar değil. Tabii günümüz aceleciliği sebebiyle yukarıdaki değişiklikler sonrası hemen kodları repoya pushladım. Proje şablonu CI hattı için bir akışla birlikte geliyor *(Bakınız [`.github/workflows/ci.yml`](.github/workflows/ci.yml))* Ancak CI hattında çalışan bir test ilk adımda patlayı verdi. Bunun sebebi, `cargo.toml` dosyasında yalnızca `database-sqlite` özelliğini açmış olmamdı. CI hattı testleri bir PostgreSQL servisine karşı çalıştırıyor *(YAML dosyasında `DATABASE_URL: postgres://...` tanımlı)*, ancak derlenen uygulamanın içinde PostgreSQL sürücüsü yoktu. Veritabanı sürücüsü Cargo feature'ı ile derleme zamanında seçildiği için bağlantı adresindeki şemanın *(`sqlite:` ya da `postgres://`)* derlenmiş sürücüyle uyuşması gerekiyor.

![laravel hello 06](./docs/images/laravel_hello_06.png)

Bu durumda yerel ortamda SQLite veritabanı ile remote' ta ise Postgresql ile devam edebiliriz diye düşündüm ki bu oldukça mantıklı bir yaklaşım. O yüzden `cargo.toml` dosyasında `database-postgres` özelliğini tekrar ekledim. İki özellik birlikte açık olduğunda framework hangi sürücüyü kullanacağını bağlantı adresinden anlıyor. Böylece CI'daki YAML dosyasına hiç dokunmadan devam edebildim.

```toml
[dependencies]
laravel-rust = { version = "0.2", features = ["database-postgres", "database-sqlite", "redis", "sqs"] }
```

Local'de testleri PostgreSQL ile çalıştırmak da mümkün pekala. Hemen docker üzerinde ayağa kaldırıp kullanabiliriz *(Yoksa Postgresql'e doğru mu gidiyoruz?)*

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

Projeye "Okurun Seyir Defteri" adını verdim. Kısaca satır aralarını çizdiğim kitaplardan çeşitli notları basitçe yöneteceğim bir tartışma uygulaması. Büyük ihtimalle kullanmayacağım ama Laravel Rust için iyi bir örnek teşkil edeceğini düşünüyorum. Önce migration dosyasını oluşturalım.

```bash
laravel make:migration create_books_table
```

Bunun üzerine `database/migrations` klasöründe zaman damgalı bir migration dosyası oluşacaktır *(`2026_12_08_200134_create_books_table.rs` gibi mesela)*. Bu dosyayı açıp `books` tablosunun şemasını tanımlayabiliriz. Pek tabii bu bir Rust dosyası.

```rust
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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

`books` tablosuna karşılık gelecek model yapısını oluşturmak için `models` klasörüne *(ki hazır olarak gelir)* bir struct ekleyip `#[model]` direktifi ile işaretlemek yeterli olacaktır.

```rust
use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub discussed_on: Date,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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

## Tohumları Ekleyelim *(Seeder)*

Projeye örnek veriler eklemek için seeder dosyalarını kullanabiliriz. Bunlar `database/seeders/` klasöründe kümelenebilirler. Örneğin birkaç kitapla ilgili veri girişi için buraya `books.rs` dosyasını ekleyebiliriz. Seeder dosyaları async fonksiyonlar olarak tanımlanır ve `#[seeder]` makrosu ile işaretlenirler.

```rust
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

Dolayısıyla `/books` URL'sine gidildiğinde `books::index` handler'ı çalışacak ve kitapların listelendiği sayfa render edilecektir. Render edilecek react sayfasını da `resources/js/pages/Books/Index.tsx` olarak oluşturmalıyız.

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

Tasarıma aldırmayın, kolayca css giydirip daha janjanlı bir hale getirebiliriz veya ajandan rica edebiliriz :D Benim gibi frontend bilmezler için yeterli olacaktır.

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

## Formu Kim Gönderebilir?

Laravel for Rust'ta doğrulama bir tiptir ve formun kimin gönderebileceğinin derleme zamanında zorunlu tutulması mümkündür. Bu aslında PHP Laravel'deki FormRequest mantığının tip güvenli bir versiyonudur diyebiliriz. Ama nasıl bir şey örnekle görmeye çalışalım.

Öncelikle handlers klasöründeki books veri yapısını aşağıdaki gibi değiştirelim.

```rust
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::Book;

#[laravel::input(fills = Book)]
#[validate(anyone)]
pub struct StoreBook {
    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        max_length(255).message(":Attribute en fazla :max karakter olabilir."),
        label = "Kitap adı",
    )]
    title: String,

    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        max_length(255).message(":Attribute en fazla :max karakter olabilir."),
        label = "Yazar",
    )]
    author: String,

    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        today_or_before.message(":Attribute ileri bir tarih olamaz."),
        invalid = "Geçerli bir tarih girin.",
        label = "Konuşulma tarihi",
    )]
    discussed_on: Date,

    #[validate(max_length(2000).message(":Attribute en fazla :max karakter olabilir."), label = "Notlar")]
    notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let books = Book::query().order_by(Book::discussed_on.desc()).get().await?;

    Ok(inertia::render("Books/Index", props! { books }))
}

pub async fn create() -> Page {
    inertia::render("Books/Create", props! {})
}

pub async fn store(Valid(form): Valid<StoreBook>) -> laravel::Result<Redirect> {
    create!(Book { ..form }).await?;

    inertia::flash("toast", "Kitap deftere eklendi.")?;

    Ok(redirect!(index))
}
```

Bunun üzerine biraz konuşmamız lazım. Önemli şeyler var.

StoreBook isimli yeni bir veri yapımız var ancak dikkat edileceği üzere bazı makrolar ile işaretlenmiş durumda. Özellikle `#[laravel::input(fills = Book)]` makrosu, bu veri yapısının Book modelini doldurmak için kullanılacağını belirtiyor. `#[validate(anyone)]` makrosu ise formun herhangi bir kullanıcı tarafından gönderilebileceğini ifade ediyor. Tabii bir takım doğrulama kurallarını da StoreBook alanlarında kullanıyoruz. Diğer yandan create ve store isimli iki handler fonksiyonu daha ekledik. `create` makrosu yine derleme zamanı için garantiler sağlıyor. Yani derleme zamanında sütunları kontrol ediyor.

Tabii yeni handler fonksiyonlarını da router'a eklememiz lazım. Bu nedenl `src/routes/web.rs` dosyasını da güncellemeliyiz.

```rust
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{books, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("books", books::index); // Burayı ekledik, diğerleri vardı.
    route.get("books/create", books::create);
    route.post("books", books::store);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
```

---

## Deney *(anyone'u kaldıralım)*

İşte şimdi kayda değer bir noktaya varacağımızı hissediyorum. StoreBook veri yapısındaki `#[validate(anyone)]` makrosunu kaldıralım ve kodu derleyelim.

![laravel hello 14](./docs/images/laravel_hello_14.png)

Ta taa! Görüldüğü üzere form verisini ifade eden veri yapısının kendisi aslında rust derleyicisi tarafında da doğrulanıyor ve güvence altına alınıyor. `anyone` yerine kullanabileceğimiz iki seçenek daha var dokümantasyona göre. `authenticated`, giriş yapmış kullanıcılar için geçerli olurken, `authorize` da belirli bir yetki fonksiyonu veya policy ile doğrulama yapmamıza olanak tanıyor.

---

## Form Sayfası

Tabi sonuç itibariyle kitaplarla ilgili notları gireceğimi bir veri giriş ekranı olmasında yarar var. Bu sefer hiç uğraşmadım ve stilleri ile birlikte bunu otomatik modda çalışan copilot'a bıraktım. Aşağıdaki gibi bir sayfa oluşturdu. *(Konum, `resources/js/pages/Books/Create.tsx`)*

```tsx
import { Form, Head, Link } from '@inertiajs/react';

export default function Create() {
    return (
        <>
            <Head title="Kitap Ekle" />
            <main className="mx-auto max-w-2xl p-8">
                <h1 className="mb-6 text-2xl font-semibold">Kitap Ekle</h1>

                <Form action="/books" method="post" className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1">
                                Kitap adı
                                <input name="title" className="rounded border p-2" />
                                {errors.title && <span className="text-sm text-red-600">{errors.title}</span>}
                            </label>

                            <label className="flex flex-col gap-1">
                                Yazar
                                <input name="author" className="rounded border p-2" />
                                {errors.author && <span className="text-sm text-red-600">{errors.author}</span>}
                            </label>

                            <label className="flex flex-col gap-1">
                                Konuşulma tarihi
                                <input type="date" name="discussed_on" className="rounded border p-2" />
                                {errors.discussed_on && (
                                    <span className="text-sm text-red-600">{errors.discussed_on}</span>
                                )}
                            </label>

                            <label className="flex flex-col gap-1">
                                Notlar
                                <textarea name="notes" rows={4} className="rounded border p-2" />
                                {errors.notes && <span className="text-sm text-red-600">{errors.notes}</span>}
                            </label>

                            <div className="flex items-center gap-4">
                                <button type="submit" disabled={processing} className="rounded bg-black px-4 py-2 text-white">
                                    Kaydet
                                </button>
                                <Link href="/books" className="text-sm underline">
                                    Vazgeç
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </main>
        </>
    );
}
```

Listeleme için de kullandığımız Index sayfasında da bazı değişiklikler yapacağız. *(Yani `resources/js/pages/Books/Index.tsx` dosyasında)* Import bildirimine Link modülünün eklenmesi, flash bilgisinin okunması ve create sayfasına yönlendiren bir link eklenmesi. Tam halini yine de paylaşayım *(Stilleri otomatik modda copilot tamamladı)*

```tsx
import { Head, Link, usePage } from '@inertiajs/react';

type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
};

export default function Index({ books }: { books: Book[] }) {
    const { props, flash } = usePage<{ name: string }>();
    const { name } = props;

    return (
        <>
            <Head title="Kitaplar" />
            <main className="mx-auto max-w-2xl p-8">
                <h1 className="mb-6 text-3xl font-semibold">{name}</h1>
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-4 rounded bg-green-100 p-3 text-green-800">
                        {flash.toast}
                    </p>
                )}
                <Link href="/books/create" className="mb-6 inline-block underline">
                    + Kitap ekle
                </Link>
                <ul className="flex flex-col gap-4">
                    {books.map((book) => (
                        <li key={book.id} className="rounded-lg border border-black/10 p-4">
                            <p className="text-lg font-medium">{book.title}</p>
                            <p className="text-sm text-gray-600">
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                            </p>
                            {book.notes && <p className="mt-2 text-sm">{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
```

Sonrasında yine build, formatlama ve test işlemlerini yapabiliriz.

```bash
cargo build
cargo fmt
npm run check:fix
npm run types:check
laravel dev
```

İlk olarak linkin gelip gelmediğine bakalım.

![laravel hello 15](./docs/images/laravel_hello_15.png)

Sonrasında üç farklı deneme yaptım. İlk olarak formu boş haliyle göndermeye çalıştım.

![laravel hello 16](./docs/images/laravel_hello_16.png)

Ardından kurala göre ileriki bir tarih seçip kayıt yapmayı denedim.

![laravel hello 17](./docs/images/laravel_hello_17.png)

Tabii geçerli bir veri girişi yapınca toast mesajı da görünüyor.

![laravel hello 18](./docs/images/laravel_hello_18.png)

---

## Route Model Binding

Adres bazlı yönlendirme işine biraz daha bakalım. Bu sefer bir modele doğrudan nasıl yönlendireceğimizi ele alacağız. Öncelikle `src/http/handlers/books.rs` show isimli bir fonksiyon bir başka deyişle handler ekleyelim.

```rust
pub async fn show(book: Book) -> Page {
    inertia::render("Books/Show", props! { book })
}
```

Fonksiyon dikkat edileceği üzer Page türü döndürmekte. İçerisinde herhangi bir veritabanı sorgusu, Option kullanımı ya da HTTP 404 için bir kontrol yok. Dümdüz bir Page dönüyor. Handler'ı kullanabilmek için pek tabii `src/routes/web.rs` de bildirimini yapmamız lazım.

```rust
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{books, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("books", books::index);
    route.get("books/create", books::create);
    route.post("books", books::store);
    route.get("books/{book}", books::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
```

Henüz detay sayfasını yazmadık ama burada neler döndüğüne kısaca değinelim.

Route'ta yer alan `{book}` parametresi, handler tarafındaki Book tipinin `snake_case` yazılmış hali. Dolayısıyla BlogPost gibi bir model söz konusu olsaydı parametre `{blog_post}` şeklinde olmalıydı. Eğer isimlerde uyuşma olmazsa framework kaydı bulamaz.

![laravel hello 20](./docs/images/laravel_hello_20.png)

`books/999` gibi bir URL geldiğinde framework, `{book}` parametresine karşılık gelen Book modelini veritabanından bulup handler'a enjekte eder. Eğer kayıt bulunamazsa otomatik olarak 404 döner.

![laravel hello 19](./docs/images/laravel_hello_19.png)

Aslında örneğimizde get metodu için yazılmış iki `books` kökü var. Biri listeleme için `books`, diğeri detay sayfası için `books/{book}`. Framework, URL'yi çözümleyip uygun handler'ı çağırıyor.

## Detay Sayfası Ekleyelim

Detay sayfası aslında seçilen kitapla ilgili detayları gösterecek. `resources/js/pages/Books` dizini altında `Show.tsx` isimli bir dosya oluşturalım. İçeriği aşağıdaki gibi tasarlayabiliriz. CSS giydirmeleri ve güzelleştirmeyi Claude yaptı. Ben burada sade halini bırakmak istiyorum. Anlamamız gereken noktalar belli. Bu sayfanın kullandığı model Book tipinde tanımlanıyor. Model üzerinden gelen verinin HTML elementleri içerisinde kullanılması ise react'in temel işleyişine uygun.

```tsx
import { Head, Link, usePage } from '@inertiajs/react';

type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
};

export default function Show({ book }: { book: Book }) {
    const { flash } = usePage();

    return (
        <>
            <Head title={book.title} />
            <main>
                {typeof flash.toast === 'string' && (
                    <p role="status">
                        {flash.toast}
                    </p>
                )}

                <Link href="/books">
                    - Tüm kitaplar
                </Link>

                <h1>{book.title}</h1>
                <p>
                    {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                </p>

                {book.notes ? (
                    <p>{book.notes}</p>
                ) : (
                    <p>Bu kitap için henüz not yok.</p>
                )}
            </main>
        </>
    );
}
```

Buna ek olarak `src/http/handlers/books.rs` dosyasındaki store fonksiyonunu aşağıdaki gibi değiştirelim. Kitap eklendikten sonra kullanıcıyı detay sayfasına yönlendirecek şekilde ayarlayabiliriz.

```rust
pub async fn store(Valid(form): Valid<StoreBook>) -> laravel::Result<Redirect> {
    let book = create!(Book { ..form }).await?;

    inertia::flash("toast", "Kitap deftere eklendi.")?;

    Ok(redirect!(show, &book))
}
```

Burada dikkat çekici noktalarda birisi `redirect!` makrosunu kullandığımız yerde URL, id gibi bilgilerin yer almaması. Makro, route tanımındaki `{book}` parametresini otomatik olarak modelin anahtarı ile dolduruluyor. Şimdi yaptıklarımızı kısaca test edelim.

```bash
cargo build
cargo fmt
npm run check:fix
npm run types:check
laravel dev
```

![laravel hello 21](./docs/images/laravel_hello_21.png)

---

## Testler

Birim testsiz olmaz. Hangi programlama dili olursa olsun eğer yazılan kodların birim testlerini yazabileceğimiz bir olanak varsa bunu kullanmak lazım. Code Coverage değerinin yüksek olması da bir yazılımın en önemli kalite göstergelerindendir. Peki neleri test edebiliriz? Örneğin yeni bir kitap eklediğimizde `/books/{}` rotasına yönlendirilip yönlendirilmediğimizi test edebiliriz. Ya da olmayan kitaplar ile ilgili detay sayfalarına gittiğimizde HTTP 404 dönüldüğünü. Son olarak eklediğimiz fonksiyonellik yeni bir kitap eklendiğinde bunu gösterdiğimiz sayfay yönlendirilmemizdi. Bunu da rust tarafındaki birim testlerle kontrol edebiliriz. Bunun için `tests` klasörüne aşağıdaki içeriğe sahip `books.rs` dosyasını ekleyerek devam edebiliriz.

```rust
use app::http::handlers::books;
use app::models::Book;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn storing_a_book_redirects_to_its_page(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/books")
        .form([
            ("title", "Saatleri Ayarlama Enstitüsü"),
            ("author", "Ahmet Hamdi Tanpınar"),
            ("discussed_on", "2026-12-01"),
        ])
        .await;

    let book = Book::query()
        .filter(Book::title.eq("Saatleri Ayarlama Enstitüsü"))
        .first_or_fail()
        .await?;

    response.assert_redirect_to(route!(books::show, &book)?);

    Ok(())
}

#[laravel::test]
async fn a_book_page_shows_the_bound_book(app: Application) -> laravel::Result<()> {
    let book = create!(Book {
        title: "Tutunamayanlar",
        author: "Oğuz Atay",
        discussed_on: civil::date(2026, 9, 12),
    })
    .await?;

    app.get(&format!("/books/{}", book.id))
        .await
        .assert_inertia()
        .component("Books/Show")
        .equals("book.title", "Tutunamayanlar");

    Ok(())
}

#[laravel::test]
async fn unknown_or_malformed_book_ids_return_404(app: Application) {
    app.get("/books/999999").await.assert_not_found();
    app.get("/books/abc").await.assert_not_found();
}
```

Burada dikkat edilmesi gereken yerlerden birisi de src klasöründe yer alan `testing.rs` dosyası. Buna göre testler kendi veritabanı kopyasında bir transaction içerisinde çalışıyor. Dolayısıyla test başlarken ortam parametrelerine göre veritabanı bağlantısı kuruluyor ve testler tamamlandığında yapılan değişiklikler geri alınıyor. Dikkat edileceği üzere rust tarafındaki testlerde web ortamının simülasyonu yapılabiliyor ve HTTP istekleri testler içerisinde gerçekleştirilebiliyor.

Testleri koşturmak için tabii PostgreSQL örneğini ele almam gerekiyor *(CI ortamlarında bir Test Container'da kullanılabilir bana kalırsa)* O yüzden önce gerekli docker container'ı başlatacağım sonra da testleri çalıştıracağım.

```bash
# Docker container'ı başlatıyorum
docker start seyir-pg
# Ortam değişkenini ayarlıyorum
set DATABASE_URL=postgres://postgres:password@127.0.0.1:5435/laravel

# Tüm testleri koşturmak için aşağıdaki gibi ilerlenebilir
cargo test
# Sadece books ile ilgili testleri koşturmak içinse şöyle ilerlenebilir
cargo test --test books

# Ortam değişkenini temizliyorum
set DATABASE_URL=
```

![laravel hello 22](./docs/images/laravel_hello_22.png)

## CI'ın Gözünden Kaçmaz

Az önce testleri koşturduğumuzda bir problemle karşılaşmamıştım ancak CI hattında işletilen `cargo clippy --all-targets -- -D warnings` komutu `app.get(&format!("/books/{}", book.id))` satırında hata üretti.

![laravel hello 23](./docs/images/laravel_hello_23.png)

---

## Kritik Bir Değişiklik Yapıyoruz

Aslında `Okurun Seyir Defteri` projesi **Laravel Rust** için bir **Hello World** düzleminde olsa da hakkını vermek de gerekiyor. Şimdi kritik bir değişiklik yapacağız ve kitaplardan alıntıları ayrı bir tablo üzerinde tutacağız. Her alıntı bir kitapla ilişkilendirilecek ve bir kitaba ait birden çok alıntı olabilecek. Çok doğal olarak bu yeni bir migration hazırlığı anlamına geliyor. Bu klasik bir kurgu aslında. Books ve quotes arasındaki ilişkiyi bir foreign key ile kuracağız. Öncelikle yeni bir migration oluşturalım.

```bash
# proje klasöründeyken
laravel make:migration create_quotes_table
```

![laravel hello 24](./docs/images/laravel_hello_24.png)

`database/migrations` klasöründe oluşan yeni rust içeriğini de aşağıdaki halde düzenleyebiliriz.

```rust
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("quotes", |table| {
            table.id();
            table.foreign_id("book_id").constrained().cascade_on_delete();
            table.text("body");
            table.integer("page").nullable();
            table.timestamps();
        })
        .await
}
```

Dikkat edileceği üzere foreign_id parametresi olarak `book_id` ifadesini kullandık. Sütun adından books tablosunun kendisi otomatik tespit edilir. `cascade_on_delete` ile bir kitap silindiğinde ona ait alıntıların da otomatik olarak silinmesi sağlanır. Migration'ı işletmek için aşağıdaki komutları çalıştırmamız yeterli.

```bash
laravel migrate
laravel migrate:status
```

![laravel hello 25](./docs/images/laravel_hello_25.png)

Veritabanı tarafında books ve quotes tabloları arasında kalıcı bir bağ oluşturduk. Bunu kod tarafında da teşkil etmeliyiz. Öncelikle alıntılar için gerekli model nesnemizi oluşturalım. `src/models/quote.rs` dosyasını oluşturup aşağıdaki gibi düzenleyebiliriz. *(`mod.rs` içinde gerekli modül bildirimlerini eklemeyi unutmayalım)*

```rust
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Book;

#[model]
pub struct Quote {
    pub id: i64,
    pub book_id: i64,
    pub body: String,
    pub page: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub book: BelongsTo<Book>,
}
```

Burada dikkat edeceğimiz kısım `belongs_to` makrosu ile işaretlenmiş olan **book** alanı. **Quote** nesnelerinin bir **Book** nesnesine ait olduğunu belirtiyoruz. *(Tipik bir O/RM yaklaşımı)* Tabii işini diğer tarafını da ayarlamalıyız. Yani Book veri yapısını da alıntılarla ilişkilendirmeliyiz. Başka bir ifadeyle bir **Book** nesnesinin birden fazla **Quote** içerebileceğini belirtmeliyiz. Bunun için Book modeline `has_many` ilişkisini eklememiz gerekir. `src/models/book.rs` dosyasını aşağıdaki hale getirelim.

```rust
use laravel::model::{HasMany, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::Quote;

#[model]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub discussed_on: Date,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub quotes: HasMany<Quote>,
}
```

**has_many** direktifinde bir parametre kullanmadık ama foreign key adını Book adından çıkardığını söyleyebiliriz, `book_id`. **belongs_to** ise field adının sonuna `_id` ekler *(book -> book_id gibi)*

## Quote Kaydetme

Şöyle bir kurguya gidebiliriz. Kitapların detay sayfası üzerinden alıntılar kaydedebiliriz. Bunun için yeni bir handler yazmak iyi olacaktır. Yani sadece quote kaydetme işini üstlenen bir endpoint oluşturabiliriz. `src/http/handlers/` klasörüne aşağıdaki içeriğe sahip `quotes.rs` dosyasını ekleyerek devam edelim.

```rust
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::books;
use crate::models::{Book, Quote};

#[laravel::input(fills = Quote)]
#[validate(anyone)]
pub struct StoreQuote {
    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        max_length(2000).message(":Attribute en fazla :max karakter olabilir."),
        label = "Alıntı",
    )]
    body: String,

    #[validate(
        min_value(1).message(":Attribute en az :min olabilir."),
        invalid = "Sayfa numarası bir tam sayı olmalı.",
        label = "Sayfa",
    )]
    page: Option<i64>,
}

pub async fn store(book: Book, Valid(form): Valid<StoreQuote>) -> laravel::Result<Redirect> {
    create!(book.quotes() { ..form }).await?;

    inertia::flash("toast", "Alıntı deftere işlendi.")?;

    Ok(redirect!(books::show, &book))
}

pub async fn destroy(book: Book, quote: Quote) -> laravel::Result<Redirect> {
    quote.delete().await?;

    inertia::flash("toast", "Alıntı silindi.")?;

    Ok(redirect!(books::show, &book))
}
```

Handler üzerinden iki fonksiyonellik sağlıyoruz. Depolama ve silme işlemleri. `store` fonksiyonu yeni bir alıntıyı kaydederken, `destroy` fonksiyonu mevcut bir alıntıyı silmek için kullanılıyor. Dikkat edileceği üzere store metodu hem model nesnesini hem de form verilerini parametre olarak almakta. Yine dikkat çekici bir diğer nokta da `redirect!` makrosu ile başka bir modüldeki handler'a yönlendirme yapılması *(adres bilgisini yine elle yazmıyoruz)*. Tabii bunlara göre `src/routes/web.rs` içerisinde de ilgili route'ları tanımlamamız gerekiyor. Güncel hali aşağıdaki gibi olmalı.

```rust
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{books, quotes, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("books", books::index);
    route.get("books/create", books::create);
    route.post("books", books::store);
    route.get("books/{book}", books::show);

    route.post("books/{book}/quotes", quotes::store);
    route
        .delete("books/{book}/quotes/{quote}", quotes::destroy)
        .scope_bindings();

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
```

Silme işleminde kullanılan adres bilgisinde iki model tanımı olduğuna dikkat edelim *(book ve quote)*. Tabii bu durumda akla şöyle bir soru gelebilir. `/books/1/quotes/6` adresindeki 6 numaralı alıntı 2 numaralı kitaba ait olsa dahi kabul edilir miydi? `scope_bindings` kullanımı sayesinde bu durum engelleniyor aslında. Zira framework'ün `{quote}` parametresini `Book::quotes` ilişkisi üzerinden çözümlenmesi sağlanıyor ve alıntı o kitaba ait değilse cevap tahmin edileceği üzere HTTP 404 oluyor. Bunu birazdan deneyip ispat etmekte yarar var.

Tekrardan kitapların detay sayfasına dönelim. Bu sayfada alıntıları ve toplam alıntı sayısını görüntülemek güzel olur. Bu nedenle `src/http/handlers/books.rs` dosyasındaki index ve show fonksiyonlarını aşağıdaki gibi güncelleyelim.

```rust
pub async fn index() -> laravel::Result<Page> {
    let books = Book::query()
        .with_count(Book::quotes)
        .order_by(Book::discussed_on.desc())
        .get()
        .await?;

    Ok(inertia::render("Books/Index", props! { books }))
}

pub async fn show(mut book: Book) -> laravel::Result<Page> {
    book.load(Book::quotes.query(|quotes| quotes.order_by(Quote::created_at.desc())))
        .await?;

    Ok(inertia::render("Books/Show", props! { book }))
}
```

> **Deney:** İlişkilerin kendiliğinden yüklenmediğini görmek için `book.load(...)` satırının **üstüne** geçici olarak `tracing::info!("{} alıntı var", book.quotes.len());` satırını ekleyip bir kitap sayfasını açabiliriz. Sayfa, `Book::quotes isn't loaded; add .with(Book::quotes) to the query` mesajıyla panikleyecektir. Deneyden sonra satırı silmeyi unutmamak lazım elbette. Aynı satırı `load` çağrısının altına koyarsak ilişki yüklenmiş olacağı için sorunsuz çalışacaktır.

Önceden sadece page döndürdüğümüz show metodu artık generic Result türünü döndüğü için hata da dönebilir hale geldi. Tabii bir diğer dikkat edilmesi nokta ise parametrenin mutable olarak işaretlenmiş olması. Bunun sebebi load metodunun relation'ı modelin içine yazmak zorunda olması. Ayrıca toplam alıntı sayısını gösterebilmek için index metodunda `with_count` fonksiyonunu kullanıyoruz. Dolayısıyla index fonksiyonunun çıktısında artık her bir kitap için `quotes_count` alanı da bulunuyor olacak. Bu alanı react tarafındaki model içinde kullanabiliriz.

## React Tarafında Düzenlemeler

Kitapların detay sayfasında alıntıları, toplam alıntı sayısı göstereceğimiz için model nesnelerinde başlayarak bir dizi değişiklik ve ilave yapmamız gerekecek. Ancak burada birde iyileştirme yapabiliriz. Book tipi birkaç sayfada geçen bir enstrüman haline geldi. Şimdi bunun yanına birde Quote tipi eklenecek. Dolayısıyla bu tipleri tek bir dosyada toplamak mantıklı bir hareket olacaktır. Bu amaçla `resources/js/` altında types isimli bir klasör açıp içerisine `models.ts` dosyasını ekleyelim.

```tsx
export type Quote = {
    id: number;
    book_id: number;
    body: string;
    page: number | null;
};

export type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
    quotes?: Quote[];
    quotes_count?: number;
};
```

`quotes` ve `quotes_count` alanlarını `?` ile isteğe bağlı olarak işaretledik. Bunun sebebi kitabın alıntısının olmaması değil, bu alanların yalnızca handler onları istediğinde JSON'a girmesi. Rust tarafında yüklenmemiş ilişkiler serileştirilen çıktıya hiç eklenmiyorlar. Liste sayfasında `with_count` kullandığımız için `quotes_count` geliyor ama `quotes` gelmiyor.

Detay sayfasında ise `load` kullandığımız için `quotes` geliyor ama `quotes_count` gelmiyor. Alıntısı olmayan bir kitabın detay sayfasında `quotes` dizisi boş bir dizi olarak gelir. Pek tabii projenin ilgili yerlerinde düzenlemeler yapmamız lazım. Örneğin index ve show typescript içeriklerindeki Book tanımlamalarını silip ortak models klasörünü refere etmeliyiz. `index.tsx` sayfasının güncel hali şöyle.

```tsx
import { Head, Link, usePage } from '@inertiajs/react';
import type { Book } from '@/types/models';

export default function Index({ books }: { books: Book[] }) {
    const { props, flash } = usePage<{ name: string }>();
    const { name } = props;

    return (
        <>
            <Head title="Kitaplar" />
            <main className="mx-auto max-w-2xl p-8">
                <h1 className="mb-6 text-3xl font-semibold">{name}</h1>
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-4 rounded bg-green-100 p-3 text-green-800">
                        {flash.toast}
                    </p>
                )}
                <Link href="/books/create" className="mb-6 inline-block underline">
                    + Kitap ekle
                </Link>
                <ul className="flex flex-col gap-4">
                    {books.map((book) => (
                        <li key={book.id} className="rounded-lg border border-black/10 p-4">
                            <Link href={`/books/${book.id}`} className="text-lg font-medium hover:underline">
                                {book.title}
                            </Link>
                            <p className="text-sm text-gray-600">
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')} ·{' '}
                                {book.quotes_count ?? 0} alıntı
                            </p>
                            {book.notes && <p className="mt-2 text-sm">{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
```

Ekstradan alıntı sayısını da gösteriyoruz.

`show.tsx` sayfasının güncel hali ise şöyle.

```tsx
import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { Book } from '@/types/models';

export default function Show({ book }: { book: Book }) {
    const { flash } = usePage();

    return (
        <>
            <Head title={book.title} />
            <main className="mx-auto max-w-2xl p-8">
                {typeof flash.toast === 'string' && (
                    <p role="status" className="mb-4 rounded bg-green-100 p-3 text-green-800">
                        {flash.toast}
                    </p>
                )}

                <Link href="/books" className="text-sm underline">
                    Tüm kitaplar
                </Link>

                <h1 className="mt-4 text-3xl font-semibold">{book.title}</h1>
                <p className="mt-1 text-gray-600">
                    {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                </p>

                {book.notes ? (
                    <p className="mt-6 whitespace-pre-line">{book.notes}</p>
                ) : (
                    <p className="mt-6 text-sm text-gray-500">Bu kitap için henüz not yok.</p>
                )}

                <section className="mt-10">
                    <h2 className="mb-4 text-xl font-semibold">Alıntılar</h2>

                    <Form
                        action={`/books/${book.id}/quotes`}
                        method="post"
                        resetOnSuccess
                        className="mb-6 flex flex-col gap-3"
                    >
                        {({ errors, processing }) => (
                            <>
                                <textarea
                                    name="body"
                                    rows={3}
                                    placeholder="Satır arasından..."
                                    className="rounded border p-2"
                                />
                                {errors.body && <span className="text-sm text-red-600">{errors.body}</span>}

                                <input
                                    type="number"
                                    name="page"
                                    placeholder="Sayfa (isteğe bağlı)"
                                    className="w-48 rounded border p-2"
                                />
                                {errors.page && <span className="text-sm text-red-600">{errors.page}</span>}

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="w-fit rounded bg-black px-4 py-2 text-white"
                                >
                                    Alıntıyı ekle
                                </button>
                            </>
                        )}
                    </Form>

                    <ul className="flex flex-col gap-3">
                        {(book.quotes ?? []).map((quote) => (
                            <li key={quote.id} className="rounded border-l-4 border-black/20 bg-gray-50 p-4">
                                <p className="italic">“{quote.body}”</p>
                                <div className="mt-2 flex items-center justify-between text-sm text-gray-600">
                                    <span>{quote.page ? `s. ${quote.page}` : ''}</span>
                                    <Link
                                        href={`/books/${book.id}/quotes/${quote.id}`}
                                        method="delete"
                                        as="button"
                                        preserveScroll
                                        className="underline"
                                    >
                                        Sil
                                    </Link>
                                </div>
                            </li>
                        ))}
                    </ul>
                </section>
            </main>
        </>
    );
}
```

Tasarımı tamamen Claude'ye bıraktım ancak kitap detaylarını gösterdiğimiz sayfada alıntıları girmek için bir form elementi kullandığımızı fark etmemiz gerekiyor. Formun action özelliği az önce oluşturduğumuz route'a yönlendiriliyor. Post talebi gönderen bir form. Formun hemen altında ise eklenen diğer alıntılarla birlikte tüm alıntıların gösterildiği bir liste yer almakta. Burası da otomatik olarak book modeli üzerinden ulaştığı quotes koleksiyonunu dolaşıyor. Şu ana kadar ki kısımlarda herhangi bir sorun olup olmadığını kontrol etmemiz de yarar var. O yüzden terminalden sırasıyla aşağıdaki komutları çalıştırıp birkaç sayfaya görsel olarak test etmekte yarar var.

```bash
cargo build
cargo fmt
cargo clippy --all-targets -- -D warnings
npm run check:fix
npm run types:check
laravel dev
```

İşte henüz okumakta olduğum Manica kitabından bir alıntı.

![laravel hello 26](./docs/images/laravel_hello_26.png)

Alıntı sayıları da artık görülebiliyor.

![laravel hello 27](./docs/images/laravel_hello_27.png)

Bu arada ekran görüntülerinden fark etmiş olmalısınız yer yer SQLite sebepli olsa gerek sorgularda yavaşlamalar söz konusu olabiliyor. Bunlar da log'lara birer uyarı mesajı olarak düşmekte. Laravel'in kendi standart threshold değerleri var ve bu değerler aşıldığında uyarı mesajları üretiliyor diye düşünüyorum. Yine bir kültürel alışkanlığın taşındığını düşünüyorum ancak ispat etmiş değilim.

## Quotes için Birim Testler

Pek tabii quotes ile ilgili de birim testler ekleyerek bazı garantileri sağlayabiliriz. Bunun için `tests` klasörüne aşağıdaki içeriğe sahip `quotes.rs` dosyasını ekleyelim.

```rust
use app::http::handlers::books;
use app::models::Book;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn a_quote_is_stored_under_its_book(app: Application) -> laravel::Result<()> {
    let book = create!(Book {
        title: "Tutunamayanlar",
        author: "Oğuz Atay",
        discussed_on: civil::date(2026, 9, 12),
    })
    .await?;

    app.post(format!("/books/{}/quotes", book.id))
        .form([("body", "Hayatı anlamak için yaşamak gerekir."), ("page", "42")])
        .await
        .assert_redirect_to(route!(books::show, &book)?);

    assert_eq!(book.quotes().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_quote_cannot_be_deleted_through_another_book(app: Application) -> laravel::Result<()> {
    let first = create!(Book {
        title: "İnce Memed",
        author: "Yaşar Kemal",
        discussed_on: civil::date(2026, 11, 14),
    })
    .await?;

    let second = create!(Book {
        title: "Kürk Mantolu Madonna",
        author: "Sabahattin Ali",
        discussed_on: civil::date(2026, 10, 10),
    })
    .await?;

    let quote = create!(first.quotes() { body: "Çukurova'nın sıcağı..." }).await?;

    app.delete(format!("/books/{}/quotes/{}", second.id, quote.id))
        .await
        .assert_not_found();

    assert_eq!(first.quotes().count().await?, 1);

    Ok(())
}
```

Testleri daha önceki kitap testlerinde olduğu gibi local ortamımdaki postgresql docker instance'ı üzerinden çalıştıracağım.

```bash
docker start seyir-pg
set DATABASE_URL=postgres://postgres:password@127.0.0.1:5435/laravel
cargo test
set DATABASE_URL=
```

![laravel hello 28](./docs/images/laravel_hello_28.png)

Gözünüzden kaçmamış olsa gerek testlerden birisi kırmızı bayrak kaldırdı. Zira az önce `scope_bindings` satırını sildim ve bir başka bir kitaba ait alıntıyı silmeye çalışan testin başarısız olduğunu gördük. Peki bu ne anlama geliyor?

## Birisi `scope_bindings` Satırını Silerse

Öncelikle bu satırı silersek ne olabilir ki diyebilirsiniz. Verdiği garantiyi birim testlerde kontrol ettiğimizi az önceki adımda ispatladık aslında. Olay şu; bir saldırgan alıntı silme route'una erişiyor, URL'deki `{book}` parametresini değiştirerek başka bir kitaba ait alıntıyı siliyor. `scope_bindings` bu durumu engellemek için route'ların parametrelerini model ilişkileri üzerinden sınırlar ve yalnızca ilgili kitaba ait alıntılara erişimi mümkün kılar şeklinde bir teori var. Birim testlerde gördüğümüz durumu görselleştirmeye çalışacağız. Basit bir simülasyon sayfası üzerinden...

Lab ortamını tesis etmek için `src/http/handlers` klasörüne `lab.rs` isimli aşağıdaki içeriğe sahip bir dosya ekleyelim.

```rust
use laravel::inertia::{self, Page, props};

use crate::models::Book;

pub async fn scope_bindings() -> laravel::Result<Page> {
    let books = Book::query().with(Book::quotes).order_by(Book::title).get().await?;

    Ok(inertia::render("Lab/ScopeBindings", props! { books }))
}
```

Hemen ardından `src/routes` klasörüne de lab route'unu ekleyelim ki onun adı da `lab.rs`.

```rust
use laravel::prelude::*;

use crate::http::handlers::lab;

pub fn routes(route: &mut Router) {
    route.get("lab/scope-bindings", lab::scope_bindings);
}
```

Normalde sayfa yönlendirmelerini `web.rs` içerisinde tanımlıyoruz. Ancak birde src klasörü altında yer alan `app.rs` dosyası var. Burayı uygulamanın çalışma zamanında işletilen enstrüman tanımlarının yapıldığı yer olarak düşünsek yeridir. Migration, schema, authorization, middleware ve pek tabii routing gibi parçaların burada tanımlandığını görebiliriz. Normalde web, api ve channel bazlı iletişim için gerekli ayarlamalar da burada `with_routing` metodu ile yapılmakta. Buraya eğer local ortamda çalışıyorsak lab ortamına ait yönlendiriciyi de ekle gibisinden bir koşullu ifade yazabiliriz. İyisi mi `app.rs` dosyasının içeriğini komple paylaşayım da daha iyi anlaşalım.

```rust
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");

            if config.app.env.is_local() {
                routing.web(routes::lab::routes);
            }
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
```

Görebildiniz mi? `with_routing` içerisinde son satıra bir if koşulu ekledik. Tabii bu satırda **config** değişkenini kullandığımız için `|routing, _|` olan kısmı `|routing, config|` olarak değiştirmemiz gerekiyor. Böylece gönül rahatlığı ile sadece kendi local makinemizde çalışırken lab route'u aktif olacak ve az önce bahsettiğimiz deneyi yapabileceğiz.

Lab ortamı için birde sayfaya ihtiyacımız var. Bu sayfa üzerinden söz konusu senaryoyu tetikleyeceğiz. Tabii bunu yazmak benim için epeyce zahmetli. Sadece ne yapması gerektiğini ve neyi simüle etmesi gerektiğini biliyorum. Bu tarifi pekala Opus gayet güzel bir şekilde cevaplayabilir ki öyle de oldu, bknz `resources/js/pages/Lab/ScopeBindings.tsx`

Bu sayfaya kolayca ulaşmak için `resources/js/pages/Books/Index.tsx` dosyasına da bir link ekliyoruz. Ancak bu link özellikle development ortamında ise görünecek şekilde ayarlanmalı. Aşağıdaki gibi mesela.

```tsx
{import.meta.env.DEV && (
    <Link href="/lab/scope-bindings">
        Laboratuvar
    </Link>
)}
```

### Simülasyon Testi

Hazırlıklar tamam. İlk olarak development ortamını çalıştıralım ve `http://127.0.0.1:8000/lab/scope-bindings` adresine gidelim. `src/routes/web.rs` dosyasındaki `scope_bindings` etkin olsun *(Varsayılan olarak öyledir)* B kitabını seçerken alıntı olarak da A kitabının bir alıntısını seçelim. Yani B kitabına ait olmayan bir alıntıyı silmeye çalışalım. Arabirim bunun olmayacağını belirtecek şekilde aşağıdaki gibi bir uyarı verecek. Örneğin ben Fundamentals of Software Architecture kitabına ait olmayan bir alıntıyı silmeye çalışıyorum.

![laravel hello 29](./docs/images/laravel_hello_29.png)

İsteği gönderelim,

![laravel hello 30](./docs/images/laravel_hello_30.png)

Pek tabii silinmek istenen alıntı ile kitap doğru eşleşiyorsa bir sorun olmadan silme işlemi gerçekleşecektir. Bu zaten beklediğimiz davranıştır.

![laravel hello 31](./docs/images/laravel_hello_31.png)

Şimdi ise `web.rs` teki `scope_bindings` fonksiyon çağrısını kaldıralım ve aynı testleri yapmaya çalışalım. Artık koruma modu devrede değil. Yine bir kitaba ait olmayan bir alıntıyı silmeyi deneyelim.

![laravel hello 32](./docs/images/laravel_hello_32.png)

Görüldüğü gibi artık kitaba ait olmayan bir alıntıyı silmeye çalıştığımızda herhangi bir engelleme olmuyor ve işlem başarılı bir şekilde gerçekleşiyor. Dolayısıyla kötü niyetli bir saldırgan bunu kullanarak verilere pekala zarar verebilir. scope bindings korumasının önemi burada ortaya çıkıyor.

## Şu ana kadar neler öğrendim?

Bu noktada durup bir toparlama yapmak isterim. "Okurun Seyir Defteri" küçük bir uygulama ama Laravel for Rust'ın birçok önemli fikrine dokunmamıza vesile oldu. Aşağıdaki notlar hem kendime hem de bu repoya göz atacaklar maceraseverlere kısa bir özet niteliğinde.

### Kurulum ve proje yapısı

- `laravel new <proje-adı> --rust` komutu Axum ve Tokio üzerine kurulu, Inertia artı React ve Tailwind ön yüzlü hazır bir iskelet üretiyor. `laravel dev` ise sunucuyu, kuyruk işçisini *(queue worker)* ve Vite ortamını tek komutla ayağa kaldırıyor.
- `src/app.rs` uygulamanın kalbi. Migration'lar, kimlik doğrulama, route dosyaları ve middleware'ler burada tek bir builder zinciriyle çalışma zamanına kayıt ediliyorlar.
- Proje adı ne olursa olsun kütüphane adı `app` olarak kalıyor. Testlerde import'lar bu yüzden `use app::` ile başlıyor.
- Framework'ün dokümantasyonu crate'in içinde dağıtılıyor. İnternette okuduğum dokümanla projemdeki sürüm farklı olabiliyor. Bunu bizzat yaşadım diyebilirim. Ana daldaki dokümanda `Transaction` yazan tip 0.2.0 sürümünde `AnyTransaction`. O yüzden kurulu sürümün dokümanına bakmak ve CLI'ın ürettiği dosyaya güvenmek en sağlıklısı gibi. Şablondaki `AGENTS.md` dosyası da yapay zeka ajanlarına tam olarak bunu söylüyor.

### Veritabanı ve migration

- Veritabanı sürücüsü Cargo feature'ı ile derleme zamanında seçiliyor. Yerelde SQLite, CI'da PostgreSQL kullanabilmek için iki feature'ı da birlikte açtım. Görüldüğü kadarıyla Framework hangi sürücüyü kullanacağını bağlantı adresinin şemasından *(`sqlite:` ya da `postgres://`)* anlayabiliyor.
- Denemeleri yaptığım `0.2.0` sürümünde Windows üzerinde SQLite ile `cargo test` çalıştırınca `InvalidPort` hatası aldım. Bu yüzden testleri yerelde Docker üzerindeki bir PostgreSQL ile çalıştırmayı tercih ettim.
- Migration'lar birer Rust dosyası, binary'nin içine derleniyor ve sadece ileri yönlü işliyor. Bir başka deyişle `down` fonksiyonu yok. Bir şeyi geri almak gerekirse yeni bir migration yazılıyor. *(Migration'lardan emin olmamızı isteyen bir kültürel bir yaklaşım. Laravel'de bunu mu benimsiyor bilemiyorum ama sanırım Java tarafındaki Flyway'de bu mantıkla çalışıyordu)*
- `foreign_id("book_id").constrained()` gibi bir ifadede yabancı anahtarın *(foreign key)* hangi tabloyu göstereceğini sütun adından otomatik olarak bulunuyor.

### Model ve tip güvenliği

- `#[model]` ile işaretlenmiş düz bir struct **ORM *(Object Relational Mapping)*** modeli oluyor. Sütunlar türlendirilmiş olduğu için `Book::discussed_on.desc()` gibi ifadelerde yapılan hatalar derleme zamanında yakalanabiliyor.
- `create!` makrosu zorunlu sütunları derleme zamanında kontrol ediyor. Bir alanı unutunca kod derlenmiyor ve hata mesajı eksik alanın adını söylüyor.
- `NULL` olabilen sütunlar `Option<T>` ile, tarih sütunlarıysa `civil::Date` ile karşılanıyor.

### Doğrulama ve yetki

- Doğrulama bir tip. `#[laravel::input(fills = Book)]` ile tanımlanan struct hem kuralları taşıyor hem de modelin hangi alanlarının formdan doldurulabileceğini belirleyen bir beyaz liste görevi görüyor. Struct'ta olmayan bir alan formla gönderilse bile yok sayılıyor.
- Formu kimin gönderebileceğini söylemek *(`anyone`, `authenticated` ya da `authorize`)* zorunlu. Bu bildirim olmazsa kod derlenmeyecektir. PHP Laravel'de unutulabilen bir şey burada derleyici tarafından garanti altına alınıyor diyebilir miyiz emin değilim ama Rust'ın etkisini görebiliyoruz bana kalırsa. Bence serinin en etkileyici deneyi burasıydı.
- Varsayılan hata mesajları İngilizce. `label` ve `.message(...)` ile Türkçeleştirmek mümkün.
- Handler yalnızca doğrulamadan geçmiş veriyi `Valid<T>` olarak alıyor. Hata varsa handler hiç çalışmıyor ve kullanıcı hatalarla birlikte forma geri dönüyor.

### Routing

- Route'lara string isimlerle değil handler fonksiyonlarıyla bağlanılıyor. Dikkat ettiyseniz `redirect!(show, &book)` ve `route!(books::show, &book)` ifadelerinde ne URL ne de id geçiyor.
- Route model binding sayesinde `show(book: Book)` gibi bir handler'a model doğrudan geliyor. Route'taki parametre adı model adının `snake_case` hali olmak zorunda. Kayıt yoksa ya da değer çözülemiyorsa 404'ü framework'ün kendisi dönüyor.
- `scope_bindings()` iç içe route'larda alt kaydın gerçekten üst kayda ait olup olmadığını kontrol ediyor. Laboratuvar sayfasında gördüğümüz gibi bu satır olmadan başka bir kitabın alıntısı çaktırmadan silinebiliyor ve uygulama bunun üstüne utanmadan bir de "başarılı oldu" mesajı gösteriyor.
- `with_routing` içinde yapılandırmaya erişilebildiği için bazı route'ları sadece belirli ortamlarda kaydetmek mümkün. Laboratuvar sayfası bu sayede yalnızca yerel ortamda yaşıyor.

### İlişkiler

- `#[has_many]` ve `#[belongs_to]` ile ilişkiler tanımlanıyor. İsimlendirme kuralları sayesinde çoğu zaman parametre vermeye gerek kalmıyor.
- İlişkiler asla arka planda kendiliğinden yüklenmiyor. Yüklenmemiş bir ilişkiye erişince uygulama panikliyor ve hangi `.with(...)` çağrısının eklenmesi gerektiğini söylüyor. N+1 problemi tasarım gereği engellenmiş durumda. Bunu da bizzat yaşadım :)
- Tek bir model için `load`, bir liste için `with`, sadece saymak için `with_count` kullanılıyor. Yüklenmemiş ilişkiler JSON çıktısına hiç girmiyor.

### Ön yüz (Inertia + React)

- `inertia::render("Books/Index", props! { books })` ile Rust'taki model doğrudan React sayfasına prop olarak gönderiliyor.
- Inertia'nın `<Form>` bileşeni doğrulama hatalarını ve formun durumunu kendisi yönetiyor. `inertia::flash` ile tek seferlik bildirimler bir sonraki sayfaya taşınabiliyor.
- Tip güvenli URL üretimi şimdilik Rust tarafıyla sınırlı. React tarafındaki `/books/${book.id}` gibi adresler halen daha elle yazılıyor.
- Tasarım tarafını büyük ölçüde Copilot ve Claude'a bıraktım. Benim gibi frontend konusunda zayıf olanlar için bu da iyi bir deneyim oldu diyebilirim.

### Test ve kalite

- `#[laravel::test]` ile yazılan testler HTTP isteklerini simüle edebiliyor.
- Her test kendi transaction'ı içinde çalışıyor ve test bitince yapılan değişiklikler geri alınıyor.
- Testlerde id'leri sabit yazmamak gerekiyor. `route!` makrosu testlerde de kullanılabiliyor.
- Şablonla gelen CI hattı oldukça titiz adımlar barındırıyor. `cargo fmt --check`, uyarıları da hata sayan `cargo clippy -- -D warnings`, TypeScript tip kontrolü ve Vite Plus'ın `vp check` adımı var. Push etmeden önce bunları yerelde çalıştırmak epeyce zaman kazandırıyor.

### Henüz denemediklerim

Laravel for Rust'ın dikkat çekici olup henüz dokunmadığım özellikleri de var. Kuyruk işleri *(queues)*, günlere yayılabilen kalıcı workflow'lar, `task::try_join!` ile eşzamanlı işler, kimlik doğrulama ve policy'ler bunların başında geliyor. Belki bir sonraki bölümün konusu olabilirler.

> Şu an itibariyle yeni özellikler eklemek veya değişiklikler yapmak için agent kullanacağım.

## Sesli Giriş

Kitaplarda altınız çizdiğim satırları bu program üzerinden veritabanına almak için metin kutusunu doldurmam gerekiyor. Macera olsun diye araya mikrofon eklemek istedim. Bas konuş düğmesine basınca sesi local storage'a kaydediyor ve ardından işlenip metne çevrilmek üzere OpenAI'ın whisper servisine gönderiliyor. İşlem bitince bir toast bildirimi ile bana haber geliyor. Linke basınca da metin kutusunda çevrilmiş ifadeyi görebiliyorum. Varsa harf hatası vs düzeltip kayıt ediyorum. Bu kurgunun mimarisi kabaca aşağıdaki gibi.

![Laravel hello 33](./docs/images/laravel_hello_33.png)

Diyelim ki Oğuz Atay'ın Tutunamayanlar kitabından altını çizdiğim bir cümleyi deftere geçirmek istiyorum. Kitabın sayfasını açıp mikrofon düğmesine basıyorum. Bu andan itibaren cümlenin üç ayrı süreçten ve bir dış servisten geçecek yolculuğu başlıyor.

Tarayıcıda her şey bellekte. Düğmeye bastığımda tarayıcının MediaRecorder API'si mikrofonu açar ve sesi küçük parçalar halinde belleğe toplar. Burada hiçbir şey diske yazılmaz. Kayıt bir **Blob *(Binary Large Object)*** olarak sadece sayfa açıkken yaşar. Ben durdur düğmesine basınca ya da 30 saniye dolunca kayıt kapanır ve parçalar tek bir WebM dosyasına dönüşür *(30 saniye sınırını sayaç değil, ayrı bir zamanlayıcı uyguluyor)* Peki ya sonrasında ne oluyor. Resimdeki oklarda yer alan numaralara göre akışı aşağıdaki gibi özetleyebiliriz:

- **(1)** Kayıt sunucuya gider. Dosya, POST metodu ile `/books/{book}/dictations` adresine gönderilir. Karşılayan `dictations::store handler` dır ama öncesinde bir doğrulama devreye girer. StoreDictation tipi dosyanın gerçekten bir ses kaydı olup olmadığını adına değil, ilk baytlarına bakarak kontrol eder. 2 MB'tan büyük ya da ses türünden olmayan bir dosya handler'a hiç ulaşmaz.
- **(2a, 2b)** Handler elindeki işi bölüştürür. Burada handler'ın işi aslında çok kısa sürüyor. Ses dosyasını `private/dictations` klasörüne yazıyor (2a) ve veritabanında dictations tablosuna "bekliyor" durumunda bir satır açıyor ve TranscribeDictation işini jobs tablosuna bırakıyor (2b). Sonrasında "Kaydın alındı, metne çevriliyor" diyerek beni kitap sayfasına geri gönderiyor. Bu sırada beklemek zorunda değilim sitede farklı sayfalarda gezebilirim.
- **(3)** Arka planda biri işi devralır. laravel dev ile birlikte çalışan kuyruk işçisi *(queue worker)* jobs tablosunu dinler ve yeni işi alır. İşe kaydın kendisi değil sadece dictations satırının kimliği yazılmıştı. İşçi, satırı veritabanından yeniden yükler ve kaldığı yerden devam eder.
- **(4, 4a)** Ses metne dönüşür. İş, ses dosyasını diskten okur (4a) ve OpenAI'ın Whisper servisine Türkçe olduğunu da söyleyerek gönderir (4). *(Burada küçük bir pürüz de yaşadım. Dosya video/webm olarak gidince OpenAI "geçersiz biçim" dedi. Dosyanın bir ses kaydı olduğunu audio/webm diye açıkça belirtince sorun çözüldü.)*
- **(4b)** Metin kalıcı hale gelir. Çevrilen metin dictations satırına yazılır ve durum "tamamlandı" olarak işaretlenir (4b). Artık ses dosyasına ihtiyaç kalmadığı için iş onu diskten siler (yine 4a). Bir şeyler ters giderse iş bir kez daha denenir. O da başarısız olursa failed metodu dosyayı temizler ve satırı "hata" olarak işaretler.
- **(5, 6)** Haber tez yayılır :D İş son olarak DictationProcessed olayını tetikler (5). Olayın yayınlanması da ayrı bir iş olarak kuyruğa girer. Yayınlamayı üstlenen iş söz konusu olayı, ayrı bir terminalde `laravel reverb:start` ile çalıştırdığım Reverb sunucusuna iletir (6).
- **(7)** Bildirim tarayıcıya ulaşır. Reverb olayı WebSocket üzerinden tarayıcıya aktarır. Sayfaların hepsini saran AppLayout içindeki Echo bu olayı yakalar ve sağ altta "sesli notun hazır" bildirimini gösterir. O sırada kitap listesindeysem ya da laboratuvar sayfasında geziniyorsam bile bildirim gelir. Bunun sebebi AppLayout'un kalıcı bir layout olarak tasarlanmış olmasıdır. Sayfalar arasında geçerken yeniden oluşturulmaz, WebSocket bağlantısı da kopmaz.
- **(8)** Döngü tamamlanır. Bildirimdeki "Alıntıya git" bağlantısına basınca sunucuya yeni bir istek gider. `books::show` handler'ı kitabın son tamamlanmış taslağını veritabanından okur, sayfaya gönderir ve metin, alıntı kutusuna yerleşmiş olarak karşımıza çıkar. Whisper'ın kaçırdığı bir harf varsa düzeltirim, sayfa numarasını yazarım ve Alıntıyı ekle düğmesi ile kayıt ederim. `quotes::store` alıntıyı kaydeder ve kullanılan taslağı siler.

Kısacası mikrofona söylediğim bir cümle, deftere girene kadar tarayıcının belleğinden, Laravel'in diskinden ve veritabanından, bir kuyruk işçisinden, OpenAI'dan ve bir WebSocket sunucusundan geçiyor. Bu kadar parçanın birbirine bu kadar az kodla bağlanabilmesi, Laravel'in kuyruk, depolama, AI SDK ve broadcasting yeteneklerini hazır getirmesi sayesinde oluyor diyebiliriz.

Tabii örneği denemek için iki terminal açmak gerekiyor. Bir tanesinde normal `laravel dev` ile laravel ortamını ayağa kaldıracağız. Diğer terminalde ise `laravel reverb:start` komutunu çalıştırarak Reverb WebSocket sunucusunu başlatmamız gerekiyor. İşte çalışma zamanından birkaç görüntü.

![laravel hello 34](./docs/images/laravel_hello_34.png)

![laravel hello 35](./docs/images/laravel_hello_35.png)

![laravel hello 36](./docs/images/laravel_hello_36.png)

![laravel hello 37](./docs/images/laravel_hello_37.png)

## Reverb Hakkında

Örnekte geçen **Reverb**, Laravel'in kendi WebSocket sunucusudur. Hani "sesli notun hazır" bildirimi var ya. İşte onu tarayıcıya atan parça olarak düşünebiliriz. Normalde HTTP iletişiminde konuşmayı tarayıcı taraf *(istemci diyelim)* başlatır. Sunucuya istek atılır ve cevabı alınır. Şu anki senaryoda ise tarayıcımız açılışta Reverb'e kalıcı bir WebSocket bağlantısı kurar. Sunucu tarafında bir olay gerçekleştiğinde Reverb bu açık bağlantıdan mesajı anında tarayıcıya gönderir.

Reverb'ün Pusher isimli bir ticari servis protokolü ile uyumlu olduğu söyleniyor. Denemedim ama ticari bir protokol ise iyidir herhalde :D

Diğer yandan bizim örneğimizde dikkat etmemiz gereken bir durum söz konusu. Örnekte kullandığımız dictations handler' ı public bir kanal kullanıyor. Bunun dışında private ve presence kanallar da mevcut. Ben bu uygulamayı bir hello world olarak ele alsam da aslında kendi makinemde gerçekten de sesli notları kolayca alıntı olarak kaydedebilmek için de kullanmayı düşünüyorum. Ancak projeyi bu haliyle yayınlasam, herkes bu kanala erişebilir ve sesli notları görebilir. Bu yüzden gerçek bir uygulamada private veya presence kanallarını kullanmak daha güvenli olacaktır. İlerleyen zamanlarda bu denemeyi farklı bir repoda daha gerçekçi bir çözüm haline getirip üyelerin kendi private kanalları üzerinden çalışmasını sağlayacak bir yapı kurmayı da istiyorum.

## Testler ve Demo Veriler için Factory Kullanımı

Model factory nesnelerini kullanarak birim testlerde tekrar eden veya demo amaçlı olarak kullanacağımız veri setlerinin üretimini kolaylaştırmak mümkün. Laravel kültürünün "test yazmak zahmetli olmasın" gibi bir anlayışı varsa tam da buna işaret ediyor diyebilirim. Örneğin aşağıdaki gibi basit bir komutu kullanıp;

```rust
Book::factory()
    .count(3)
    .has(Book::quotes, Quote::factory().count(2))
    .create()
```

Üç kitabı ilişkili alıntıları ile birlikte oluşturmak mümkün hale geliyor. Tabii burada veriler lorem ipsum tarzında oluşuyor ancak birim testlerde içerik önemli değil, yapının doğru çalışması yeterli. Bu amaçla uygulamaya yeni kod parçaları eklendi. Örneğin kitaplar için kullanılacak factory nesnesi aşağıdaki gibi tasarlanabiliyor.

```rust
#[factory(Book)]
pub struct BookFactory;

impl BookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Book> {
        create!(Book {
            title: fake.words(3),
            author: fake.name(),
            discussed_on: fake.past_date(365.days()),
        })
    }

    pub fn with_notes(self) -> Self {
        self.state(|book, fake| book.notes(fake.paragraph()))
    }
}
```

Hatta örnek uygulamamızda kitapların alıntıları da tutuluyor. Dolayısıyla alıntılar için de bir factory nesnesi oluşturabiliriz ve hatta içinde `Book::factory` yi de kullanabiliriz.

```rust
#[factory(Quote)]
pub struct QuoteFactory;

impl QuoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Quote> {
        create!(Quote {
            book: Book::factory(),
            body: fake.sentence(),
            page: fake.number(1..=400_i64),
        })
    }
}
```

Dikkat edileceği üzere book alanı `Book::factory()` kullanılarak oluşturuluyor. Bu sayede her alıntı için ilişkili bir kitap otomatik olarak yaratılıyor ve test verisi olarak kullanılabiliyor. Buna göre birim testlerde tekrarlı kod blokları azalacak, daha da sadeleşecek ve test verisi yönetimi kolaylaşacak. Etkiyi görmek için kitaplar için yeni bir birim testi aşağıdaki gibi ekleyebiliriz.

```rust
#[laravel::test]
async fn the_book_list_counts_quotes(app: Application) -> laravel::Result<()> {
    Book::factory()
        .has(Book::quotes, Quote::factory().count(3))
        .create()
        .await?;

    app.get("/books")
        .await
        .assert_inertia()
        .component("Books/Index")
        .equals("books.0.quotes_count", 3);

    Ok(())
}
```

Bu test, kitapların listelendiği sayfada her kitabın alıntı sayısının doğru şekilde gösterilip gösterilmediğini kontrol ediyor. `Book::factory().has(Book::quotes, Quote::factory().count(3))` ifadesi ile her kitap için 3 alıntı oluşturuluyor ve ardından `/books` endpoint'ine yapılan istek sonucunda bu sayının doğru şekilde dönüp dönmediği doğrulanıyor.

Bir diğer avantajımız da bu factory nesnelerini kullanarak seed verisi oluşturabilmek. Demolarda neyin nasıl çalıştığını görmek için veriye ihtiyaç duyduğumuzda pekala işe yarayacaktır. Örneğimizde default olarak kullandığımız bir seed veri yapısı var. Ekstradan demolar için de bir tane ekleyelim. Bunun için `database/seeders` klasöründe `demo.rs` dosyasını ekledim.

```rust
use laravel::db::seeder;
use laravel::model::Faker;

use crate::models::{Book, Quote};

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    Faker::seed(42);

    Book::factory()
        .with_notes()
        .count(12)
        .has(Book::quotes, Quote::factory().count(4))
        .create()
        .await?;

    Ok(())
}
```

Neler yapıyor dersek:

- Faker seed'i ile rastgele veri üretimi için sabit bir başlangıç değeri belirleniyor.
- 12 adet kitap oluşturuluyor ve her kitap için notlar ekleniyor.
- Her kitap için 4 adet alıntı oluşturuluyor.
- Oluşturulan kitaplar ve alıntılar veritabanına kaydediliyor.

Uygulamayı bu demo verisi ile başlatmak için aşağıdaki komutu kullanmalıyız.

```bash
laravel db:seed demo
```

![laravel hello 38](./docs/images/laravel_hello_38.png)

Ardından yine `laravel dev` ile uygulamayı başlatıp içeriğini kontrol edebiliriz. Tabii testleri de mutlaka koşturalım derim.

![laravel hello 39](./docs/images/laravel_hello_39.png)

Eyvahlar olsun. Önceden eklediklerim arasında bir sürü lorem ipsum verisi eklendi :D Panik yapmaya gerek yok. Aşağıdaki komut ile tekrardan veriyi sıfırlayabiliriz. Ama tabii sonradan eklenen veriler kaybolacaktır. İşte komut;

```bash
laravel migrate:fresh --seed
```

![laravel hello 40](./docs/images/laravel_hello_40.png)

Tabii ben ilk etaptaki demo kitap bilgilerinin de eklendiğini düşünürken birde ne göreyim! `database/seeders/books.rs` içindeki kitap bilgileri de hiç eklenmemiş. Ortada tertemiz tablolar var. Aslında bu son derece doğal zira varsayılan olarak çalışan seed fonksiyonu sadece `database/seeders/mod.rs` içeriğini kullanıyor. Orayı aşağıdaki gibi değiştirip kitapları da ekleyebiliriz.

```rust
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Can Cey Rambo",
        email: "can.cey.rambo@example.com",
    })
    .await?;

    books().await?; // Yani bu satırı eklemek gerekiyordu

    Ok(())
}
```

---

## Değişiklik Günlüğü

Projede yapılan değişikliklerin tarih sırasıyla özetini, Laravel for Rust sürüm geçişleri de dahil olmak üzere [CHANGELOG.md](CHANGELOG.md) dosyasında bulabilirsiniz.
