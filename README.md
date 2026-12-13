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

Projeye "Okurun Seyir Defteri" adını verdim. Kısaca satır aralarını çizdiğim kitaplardan çeşitli notları basitçe yöneteceğim bir tartışma uygulaması. Büyük ihtimalle kullanmayacağım ama Laravel Rust için iyi bir örnek teşkil edeceğini düşünüyorum. Önce migration dosyasını oluşturalım.

```bash
laravel make:migration create_books_table
```

Bunun üzerine `database/migrations` klasöründe zaman damgalı bir migration dosyası oluşacaktır *(`2026_12_08_200134_create_books_table.rs` gibi mesela)*. Bu dosyayı açıp `books` tablosunun şemasını tanımlayabiliriz. Pek tabii bu bir Rust dosyası.

```rust
use laravel::db::AnyTransaction;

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

## Tohumları Ekelim *(Seeder)*

Projeye örnek veriler eklemek için seeder dosyalarını kullanabiliriz. Bunlar `database/seeders/` klasörüde kümelenebilirler. Örneğin birkaç kitapla ilgili veri girişi için buraya `books.rs` dosyasını ekleyebiliriz. Seeder dosyaları async fonksiyonlar olarak tanımlanır ve `#[seeder]` makrosu ile işaretlenirler.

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

Ta taa! Görüldüğü üzere form verisini ifade eden veri yapısının kendisi aslında rust derleyicisi tarafında da doğrulanıyor ve güvence altına alınıyor. `anoyone` yerine kullanabileceğimiz iki seçenek daha var dokümantasyona göre. `authenticated`, giriş yapmış kullanıcılar için geçerli olurken, `authorize` da belirli bir yetki fonksiyonu veya policy ile doğrulama yapmamıza olanak tanıyor.

---

## Form Sayfası

Tabi sonuç itibariyle kitaplarla ilgili notları gireceğimi bir veri giriş ekranı olmasında yarar var. Bu sefer hiç uğraşmadım ve stilleri ile birlikte bunu otomatik modda çalışan copilot'a bıraktım. Aşağıdaki gibi bir sayfa oluşturdu. *(Konum, `resources/js/Pages/Books/Create.tsx`)*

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

Listeleme için de kullandığımız Index sayfasında da bazı değişikliler yapacağız. *(Yani `resources/js/pages/Books/Index.tsx` dosyasında)* Import bildirimine Link modülünün eklenmesi, flash bilgisinin okunması ve create sayfasına yönlendiren bir link eklenmesi. Tam halini yine de paylaşayım *(Stilleri otomatik modda copilot tamamladı)*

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

Ardından kurala göre ileriki bir tarih seçil kayıt yapmayı denedim.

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

Fonksiyon dikkat edileceği üzer Page türü döndürmekte. İçerisinde herhangibi veritabanı sorgusu, Option kullanımı ya da HTTP 404 için bir kontrol yok. Dümdüz bir Page dönüyor. Handler'ı kullanabilmek için pek tabii `src/routes/web.rs` de bildirimini yapmamız lazım.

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

Route'ta yer alan `{book}` parametresi, handler tarafındaki Book tipinin `snake_case` yazılmış hali. Dolayısıyla BlogPost gibi bir model söz konusu olsaydaı parametre `{blog_post}` şeklinde olmalıydı. Eğer isimlerde uyuşma olmazsa framework kaydı bulamaz.

![laravel hello 20](./docs/images/laravel_hello_20.png)

`books/999` gibi bir URL geldiğinde framework, `{book}` parametresine karşılık gelen Book modelini veritabanından bulup handler'a enjekte eder. Eğer kayıt bulunamazsa otomatik olarak 404 döner.

![laravel hello 19](./docs/images/laravel_hello_19.png)

Aslında örneğimizde get metodu için yazılımış iki `books` kökü var. Biri listeleme için `books`, diğeri detay sayfası için `books/{book}`. Framework, URL'yi çözümleyip uygun handler'ı çağırıyor.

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

Burada dikkat edilmesi gereken yerlerden birisi de src klasöründe yer alan `testing.rs` dosyası. Buna göre testler kendi veritabanı kopyasında bir transaction içerisinde çalışıyor. Dolayısıyla test başlarken ortam parametrelerine göre veritabanı bağlantısı kuruluyor ve testler tamamlandığında yapılan değişiklikler geri alınıyor. Dikkat edileceğiz üzere rust tarafındaki testlerde web ortamının simülasyonu yapılabiliyor ve HTTP istekleri testler içerisinde gerçekleştirilebiliyor.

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

Aslında `Okurun Seyir Defteri` projesi **Laravel Rust** için bir **Hello World** düzleminde olsa da hakkını vermek de gerekiyor. Şimdi kritik bir değişiklik yapacağız ve kitaplardan alıntıları ayrı bir tablo üzerinde tutuacağız. Her alıntı bir kitapla ilişkilendirilecek ve bir kitaba ait birden çok alıntı olabilecek. Çok doğal olarak bu yeni bir migration hazırlığı anlamına geliyor. Bu klasik bir kurgu aslında. Books ve quotes arasındaki ilişkiyi bir foreign key ile kuracağız. Öncelikle yeni bir migration oluşturalım.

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

// MACERA DEVAM EDECEK
