# Değişiklik Günlüğü

Okurun Seyir Defteri üzerinde yapılan çalışmaların tarih sırasıyla özeti. Yeni değişiklikler en üstte yer alıyor. Parantez içindeki kısaltmalar ilgili commit'lere karşılık geliyor. Her adımın ayrıntılı anlatımı için [README](README.md) dosyasına bakabilirsiniz.

Biçim olarak [Keep a Changelog](https://keepachangelog.com/tr-TR/1.1.0/) yaklaşımını takip ediyorum.

## 2026-12-29 · Model factory'leri

### Eklendi

- `Book`, `Quote` ve `Dictation` modelleri için factory'ler eklendi. `BookFactory` isteğe bağlı not ekleyen bir `with_notes()` durumu sunuyor. `QuoteFactory` ve `DictationFactory` ise ebeveyn kitabı kendileri üretiyor. `DictationFactory` içindeki `done()` ve `failed()` durumları, kuyruk işçisinin bıraktığı son hali taklit ediyor *(ae6983f)*.
- Kitap listesindeki alıntı sayısını (`quotes_count`) ve alıntı kaydedilince bekleyen diktelerin silinmediğini doğrulayan iki yeni test eklendi *(25bae5c)*.
- Factory'lerle 12 kitap ve 48 alıntı üreten `demo` seeder'ı eklendi. `Faker::seed(42)` sayesinde her çalıştırmada aynı veriler oluşuyor. Seeder varsayılan seeder'a bağlı değil, `laravel db:seed demo` ile ayrıca çalıştırılıyor *(62ac1af)*.

### Değişti

- Testlerdeki tekrarlanan `create!(Book { ... })` blokları `Book::factory()` çağrılarıyla değiştirildi. Testler artık sadece önemsedikleri sütunları açıkça yazıyor *(25bae5c)*.

### Düzeltildi

- Varsayılan `database` seeder'ı `books` seeder'ını çağırmıyordu. Bu yüzden `laravel migrate:fresh --seed` komutu sadece kullanıcıyı oluşturuyor, örnek kitapları eklemiyordu *(62ac1af)*.

## 2026-12-27 · Sesli alıntı

### Eklendi

- Kitap sayfasına en fazla 30 saniyelik ses kaydı alan bir mikrofon düğmesi eklendi.
- Kayıtlar `dictations` tablosunda tutuluyor ve `TranscribeDictation` job'u ile OpenAI Whisper (`whisper-1`) üzerinden metne çevriliyor. Çeviri bitince ses dosyası siliniyor.
- Çeviri bitince Reverb üzerinden yayınlanan `DictationProcessed` olayı, hangi sayfada olunursa olsun bir bildirim gösteriyor. Bildirimdeki bağlantı kitap sayfasını açıyor ve metin alıntı kutusuna taslak olarak yerleşiyor.
- API anahtarı olmadan denemek için `DICTATION_FAKE` ayarı eklendi.
- Yükleme, kuyruk, çeviri, taslak ve temizlik akışını kapsayan testler eklendi.

### Düzeltildi

- Kitap sayfası çevrilen metni `draft` prop'u olarak almıyordu.
- Alıntı kaydedildikten sonra `resetOnSuccess` metin kutusunu taslak metniyle yeniden dolduruyordu. Form artık taslak değişince yeniden oluşturuluyor.
- Kayıtlar OpenAI'ye `video/webm` içerik türüyle gidiyordu ve "Invalid file format" hatası alınıyordu. Artık `audio/webm` olarak gönderiliyor.

## 2026-12-26 · Laravel for Rust 0.6.0'a geçiş

### Değişti

- `laravel-rust` bağımlılığı `0.2` sürümünden `0.6` sürümüne yükseltildi. Ara sürümlerdeki değişiklikler framework'ün resmi [yükseltme rehberine](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md) göre tek tek kontrol edildi.
- Migration imzalarında `AnyTransaction` tipi `Transaction` olarak değiştirildi *(users, books ve quotes migration'ları)*. 0.3.0 ile birlikte sqlx kaldırıldı ve veritabanı API'si tek bir tip kümesinde birleşti. Cache ve jobs migration'ları framework makrolarıyla tanımlandığı için değişmedi.
- `web.rs` dosyasındaki fallback route'undan `without_middleware::<PreventRequestForgery>()` çağrısı, `api.rs` dosyasından da fallback tanımı kaldırıldı. 0.3.0'dan beri fallback'ler yalnızca `GET` ve `HEAD` isteklerine bakıyor ve API önekinin altındaki bilinmeyen adreslere framework kendisi JSON biçiminde bir 404 dönüyor.

### Notlar

- Migration dosyalarının adlarına dokunulmadı. Yeni şablonda `sessions` tablosu ayrı bir dosyaya taşınmış ve migration numaraları değişmiş olsa da Laravel çalışmış migration'ları dosya adıyla takip ettiği için bu yapıya geçilmedi.
- 0.4.0 ile birlikte `scope_bindings` kullanan route'larda iki model arasında bir ilişki tanımlı olması zorunlu. `Book` modelindeki `#[has_many] quotes` ilişkisi bu şartı zaten karşılıyor.
- 0.2.0 sürümünde Windows üzerinde SQLite ile testleri çalıştırırken alınan `InvalidPort` hatası, rusqlite'a geçişle birlikte ortadan kalktı.

## 2026-12-19 · Laboratuvar sayfası ve düzeltmeler

### Eklendi

- Sadece yerel ortamda *(`APP_ENV=local`)* kaydedilen laboratuvar route'u eklendi. Route, `app.rs` içindeki `with_routing` bloğunda ortama göre koşullu olarak kaydediliyor *(79edca4)*.
- `scope_bindings` korumasını ekranda gösteren `/lab/scope-bindings` sayfası eklendi. Sayfa, başka bir kitabın alıntısını silmeye çalışan bir isteği `fetch` ile gönderip sonucu ve veritabanının son halini yan yana gösteriyor *(7293a15)*.

### Düzeltildi

- Liste sayfasında "Laboratuvar" bağlantısı "Kitap ekle" bağlantısının içinde kalıyordu. İç içe bağlantı geçersiz bir HTML olduğu için ikisi yan yana alındı. Ayrıca `books.rs` içindeki import'lar birleştirildi ve `types/models.tsx` dosyası `models.ts` olarak yeniden adlandırıldı *(5e58c8d)*.

### Belgeler

- README'deki yanıltıcı bölümler düzeltildi: migration imzası, CI hatasının asıl sebebi, Windows'taki `InvalidPort` hatası, `#[validate(anyone)]` açıklaması, dosya yolları ve adım numaraları. Sona "Şu ana kadar neler öğrendim?" bölümü eklendi *(43c297e)*.

## 2026-12-13 / 2026-12-16 · Alıntılar ve model ilişkileri

### Eklendi

- Kitaplara bağlı `quotes` tablosu için migration eklendi. `book_id` sütunu gerçek bir yabancı anahtar ve kitap silindiğinde alıntılar da siliniyor.
- `Quote` modeli ile `#[has_many]` ve `#[belongs_to]` ilişkileri eklendi *(bcaee35)*.
- Alıntıları kaydeden ve silen handler'lar eklendi. Silme route'u, alıntının adresteki kitaba ait olup olmadığını `scope_bindings()` ile kontrol ediyor *(ef8af19)*.
- Kitap detay sayfasında alıntılar `load` ile yükleniyor, liste sayfasında alıntı sayıları `with_count` ile gösteriliyor *(6958be0)*.
- Detay sayfasına alıntı ekleme formu ve silme düğmesi eklendi. `Book` ve `Quote` tipleri `resources/js/types` altında ortak bir dosyada toplandı *(8a10219)*.
- Alıntının doğru kitaba kaydedildiğini ve başka bir kitabın adresi üzerinden silinemediğini doğrulayan testler eklendi *(0f29d73)*.

### Belgeler

- README'ye alıntılar, model ilişkileri ve N+1 koruması bölümleri eklendi *(2347844, 92667fb)*.

## 2026-12-13 · Route model binding

### Eklendi

- Kitap detay sayfası eklendi. `show` handler'ı kitabı route model binding ile doğrudan parametre olarak alıyor. Kayıt yoksa ya da id çözülemiyorsa 404'ü framework kendisi dönüyor *(ca4bd03)*.
- Yeni eklenen kitap kaydedildikten sonra kendi detay sayfasına yönlendiriliyor *(8fd58eb)*.
- Yönlendirmeyi, detay sayfasını ve 404 davranışını doğrulayan ilk entegrasyon testleri eklendi *(9c3379c)*.

### Düzeltildi

- Testteki gereksiz `&` işareti CI'daki `clippy -D warnings` adımına takılıyordu, kaldırıldı *(4491804)*.

### Belgeler

- README'ye route model binding ve testler bölümleri eklendi *(6ecc099)*.

## 2026-12-09 · Kitap ekleme ve tip olarak doğrulama

### Eklendi

- Formdan gelen veriyi temsil eden `StoreBook` girdi tipi eklendi. Doğrulama kuralları Türkçe mesajlarla tanımlandı ve formu kimin gönderebileceği `#[validate(anyone)]` ile belirtildi *(02929a0)*.
- Kitap ekleme formu sayfası eklendi *(230694b)*.
- Liste sayfasına forma giden bağlantı ve `inertia::flash` ile gönderilen bildirim eklendi *(8553c5e)*.

### Düzeltildi

- CI'da yakalanan Rust ve React tarafındaki format hataları düzeltildi *(3265cfa, 91529ab)*.

### Belgeler

- README'ye doğrulama ve form bölümleri eklendi *(4b8f471)*.

## 2026-12-08 / 2026-12-09 · Kitap listesi

### Eklendi

- `books` tablosu için migration eklendi *(de0fe3a)*.
- `Book` modeli ve örnek kitapları ekleyen seeder eklendi *(6360edb)*.
- Kitapları Inertia ile React sayfasında listeleyen handler, route ve sayfa eklendi *(2cb54ab)*.

### Değişti

- PostgreSQL ve SQLite sürücüleri birlikte açıldı. Geliştirme yerelde SQLite ile, testler CI'da PostgreSQL ile çalışıyor *(ce92d6a)*.

## 2026-12-08 · Başlangıç

### Eklendi

- `laravel new hello-world --rust` komutuyla Inertia ve React önyüzlü iskelet oluşturuldu. Veritabanı olarak SQLite ayarlandı ve uygulama adı "Okurun Seyir Defteri" olarak belirlendi *(d962b68)*.
