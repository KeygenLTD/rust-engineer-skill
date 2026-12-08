# Rust Engineer Skill — Türkçe

**Codex, Claude Code, Cursor, Grok, OpenCode ve Pi için Rust odaklı yapay zekâ geliştirme becerisi.**

Ajanın yalnızca kod yazmasını değil, gerçek işlevleri tamamlamasını ve test kanıtlarını sunmasını hedefler. Ajan işi yürütür; Rust CLI gerçek doğrulama komutlarını çalıştırır ve başarısız kontrollerde sıfırdan farklı çıkış kodu döndürür.

## Kurulum

```sh
git clone https://github.com/KeygenLTD/rust-engineer-skill.git
cd rust-engineer-skill
cargo install --locked --path rust-engineer
```

| Ajan | Beceri kurulum komutu |
|---|---|
| Codex | `rust-engineer install --agent codex` |
| Claude Code | `rust-engineer install --agent claude` |
| Cursor | `rust-engineer install --agent cursor` |
| Grok | `rust-engineer install --agent grok` |
| OpenCode | `rust-engineer install --agent opencode` |
| Pi | `rust-engineer install --agent pi` |
| Ortak beceri dizini | `rust-engineer install --agent agents` |

Ajanı yeniden başlatın veya beceri listesini yenileyin. Codex'te desteklenen arayüzlerde `$rust-engineer`, Claude Code'da `/rust-engineer` ile beceriyi seçebilirsiniz; diğer istemcilerde beceri seçiciyi kullanın veya kurulan SKILL.md dosyasını açıkça belirtin.

**Örnek istem:** Rust Engineer Skill kullanarak bu projeye gerçek kimlik doğrulaması ekle. Yetkisiz erişim ve oturum iptalini test et, Kani ile ilgili değişmezleri doğrula, mutasyon ve uçtan uca testleri çalıştır; kanıt olmadan tamamlandı deme.

## Doğrulama

- Cargo fmt, check, Clippy ve test.
- Doğrulama defteri ve değişen kodun eski kanıtını geçersiz sayma.
- İzole dosya kopyasında gerçek mutasyon denemesi.
- Kani, Cargo Mutants, Cargo Audit ve Cargo Deny entegrasyonu; harici araçların önceden kurulması gerekir.
- Adlandırılmış gerçek entegrasyon testleri.

```sh
rust-engineer check
rust-engineer verify init
rust-engineer --help
```

Projenizin gerçek özelliklerini deftere ekleyip testlerini çalıştırın. [Teknik belgeler](docs/rust-engineer.md) ve [Rust geçiş durumu](docs/rust-migration.md).

Native beceri dosyasının kurulumu test edilmiştir; gerçek Codex/Claude Code/Cursor oturumlarında uçtan uca doğrulama henüz yapılmadı. Orijinal gelişmiş 100x özelliklerinin bir kısmı hâlâ Node.js gerektirir. Bu sürüm üretime hazır olma garantisi vermez.

MIT lisansı. Orijinal proje: [100x Engineer Skill](https://github.com/DeadInternetStudios/100x-engineer-skill). [Lisans](LICENSE) ve [telif bildirimleri](NOTICE.md) korunmaktadır.
