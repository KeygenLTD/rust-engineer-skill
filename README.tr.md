# Rust Engineer Skill — Türkçe

![Rust Engineer Skill — native Rust verification for AI coding agents](docs/images/rust-engineer.svg)

**Codex, Claude Code, Cursor, Grok, OpenCode, Pi, DeepSeek Harness Desktop, DeepSeek-TUI, Hermes Agent, Google Antigravity, Gemini CLI, Qwen Code, GitHub Copilot CLI ve OpenClaw için Rust odaklı yapay zekâ geliştirme becerisi.**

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
| DeepSeek Harness (Desktop / CLI) | `rust-engineer install --agent deepseek` |
| DeepSeek-TUI | `rust-engineer install --agent deepseek-tui` |
| Hermes Agent | `rust-engineer install --agent hermes` |
| Google Antigravity | `rust-engineer install --agent antigravity` |
| Gemini CLI | `rust-engineer install --agent gemini` |
| Qwen Code | `rust-engineer install --agent qwen` |
| GitHub Copilot CLI | `rust-engineer install --agent copilot` |
| OpenClaw | `rust-engineer install --agent openclaw` |
| Ortak beceri dizini | `rust-engineer install --agent agents` |

[Ajan dizinleri ve resmî kaynaklar](docs/agents.md). Resmî DeepSeek Harness masaüstü uygulaması için `deepseek`, ayrı terminal ajanı için `deepseek-tui` kullanın.

Ajanı yeniden başlatın veya beceri listesini yenileyin. Codex'te desteklenen arayüzlerde `$rust-engineer`, Claude Code'da `/rust-engineer` ile beceriyi seçebilirsiniz; diğer istemcilerde beceri seçiciyi kullanın veya kurulan SKILL.md dosyasını açıkça belirtin.

**Örnek istem:** Rust Engineer Skill kullanarak bu projeye gerçek kimlik doğrulaması ekle. Yetkisiz erişim ve oturum iptalini test et, Kani ile ilgili değişmezleri doğrula, mutasyon ve uçtan uca testleri çalıştır; kanıt olmadan tamamlandı deme.

## 48 ajan için kurulum hedefi

Ek hedefler: Kimi Code CLI, Cline, Windsurf, Roo Code, Kilo Code, Kiro CLI, JetBrains Junie, Amp, Replit, Zed, Warp, Continue, Goose, OpenHands, Factory Droid, Devin for Terminal, Trae, Augment, MiniMax Code, Mistral Vibe, Qoder, Crush, Tabnine CLI, IBM Bob, AiderDesk, CodeBuddy, Deep Agents, Rovo Dev, iFlow CLI, Zencoder / Zenflow, Neovate, Command Code, CodeArts Agent, Sarvam Code. [Tüm yeni kurulum komutları](docs/agents.md#additional-native-installation-targets) veya `rust-engineer agents`. Ortak dizin hedefi sayıya dahil değildir. Canlı ajan oturumları değil, yerel kurulum hedefleri sayılmaktadır.

## Yerel proje yönetimi

Proje tanımı, kabul kriterleri, karar kaydı, süre sınırı, gerçek harici denetçi komutu, süreli watchdog, Chromium ekran görüntüsü galerileri, aday worktree karşılaştırması ve oturum arşivleme için [Rust iş akışı komutları](docs/workflow.md).

## Doğrulama

- Cargo fmt, check, Clippy ve test.
- Doğrulama defteri ve değişen kodun eski kanıtını geçersiz sayma.
- İzole dosya kopyasında gerçek mutasyon denemesi.
- Kani, Cargo Mutants, Cargo Audit ve Cargo Deny entegrasyonu; harici araçların önceden kurulması gerekir.
- Adlandırılmış gerçek entegrasyon testleri.

```sh
rust-engineer doctor
rust-engineer check
rust-engineer verify init
rust-engineer report
rust-engineer --help
```

Projenizin gerçek özelliklerini deftere ekleyip testlerini çalıştırın. [Teknik belgeler](docs/rust-engineer.md) ve [Rust geçiş durumu](docs/rust-migration.md).

Native beceri dosyasının kurulumu test edilmiştir; gerçek Codex/Claude Code/Cursor oturumlarında uçtan uca doğrulama henüz yapılmadı. Ana dal yalnızca Rust tabanlı bağımsız dağıtımı içerir; Node.js gerekmez. Önceki 100x sürümü legacy/100x-node dalında korunur; bazı gelişmiş prototip ve ajan orkestrasyonu modları henüz tam eşdeğer değildir. Bu sürüm üretime hazır olma garantisi vermez.

MIT lisansı. Orijinal proje: [100x Engineer Skill](https://github.com/DeadInternetStudios/100x-engineer-skill). [Lisans](LICENSE) ve [telif bildirimleri](NOTICE.md) korunmaktadır.
