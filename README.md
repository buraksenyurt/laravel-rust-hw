# Laravel Rust ile Hello World

Her şey her şeyin rust ile yeniden yazılmaya başlaması ile başladı :) Bu sefer de Laravel framwork'ün kültürü rust ile yeniden yazılmaya çalışılıyor. İlk etapta konu ile ilgili şunları söyleyebiliriz;

- Template uygulama [şurada](https://github.com/laravel/rust)
- Framework çekirdeği ise [burada](https://github.com/laravel/rust-framework) yayınlanıyor. Dolayısıyla oluşturacağımız hello world uygulamasının `cargo.toml` dosyasında `laravel-rust` küfesine bir bağımlılık ekleniyor. Bu bağımlılığın hazır olarak gelen feature'ları da var. Örneğin `database-sqlite`, `redis` ve `sqs` gibi.
- Altyapıda Axum ve Tokio küfeleri kulanılıyor. Çalışma bunlar üzere PHP Laravel'den alışkın olunan ergonomiyi ekliyor.
- Şu an beta aşamasında bir proje olduğunu hatırlatalım ve hatta bu satırları yazarken [Go](https://laravel.com/blog/introducing-laravel-for-go) sürümü bile var.

Teknik olarak öne çıkan yanları da var elbette;

- Her şeyden önce rust'ın katı derleme ve bellek güvenliği kurallarını uyguluyor.
- Sadece `#[model]` trait' ile işaretlenmiş düz bir struct ORM modeli haline gelebiliyor. Sütunlar tip güvenli olacağından örneğin bir `i32` sütununa string atamaya çalıştığınızda derleme zamanı hatası almamız çok olası.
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
