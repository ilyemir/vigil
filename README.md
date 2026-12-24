<div align="center">
  <img src="assets/logo.svg" alt="KADRAN logosu" width="88" height="88" />
  <h1>KADRAN</h1>
  <p>Rust ile yazılmış, 5 farklı pixel-art dünyaya ve 48 kHz prosedürel ses motoruna sahip hafif ders çalışma kronometresi.</p>

  <p>
    <img src="https://img.shields.io/badge/Rust-Edition_2024-F09B36?logo=rust&logoColor=white" alt="Rust Edition 2024" />
    <img src="https://img.shields.io/badge/License-MIT-7DC47F" alt="MIT License" />
    <img src="https://img.shields.io/badge/Art-5x_320x180_Pixel_Worlds-F7CE52" alt="5 Pixel Art Worlds" />
    <img src="https://img.shields.io/badge/Audio-48kHz_DSP-4CD4E3" alt="48kHz DSP" />
  </p>
</div>

<p align="center">
  <img src="assets/screenshots/kadran-live.gif" alt="KADRAN canlı kamp ateşi ve şövalye animasyonu" width="100%" />
</p>

## 5 Pixel-Art Dünyası

Her dünya `320×180` çözünürlükte gerçek zamanlı piksel animasyonlarıyla (`TextureOptions::NEAREST`) tam ekran çalışır. Renk paletindeki tek vurgu rengi doğrudan sahnedeki ışık kaynağından alınır (`DESIGN.md`). `G` tuşuyla dünyalar arasında geçiş yapılır.

| Şövalye (`knight`) | Kedi (`cat`) |
| :---: | :---: |
| ![Şövalye kamp ateşi](assets/screenshots/world-knight.png) | ![Yağmurlu pencere kedisi](assets/screenshots/world-cat.png) |
| Titreşen kamp ateşi, rüzgara duyarlı kıvılcımlar, kemer altında yıldızlar | Pencere yağmuru, tüten kupa buharı, sıcak masa lambası |

| Night City (`cyberpunk`) | İstasyon (`station`) |
| :---: | :---: |
| ![Night City balkon](assets/screenshots/world-cyberpunk.png) | ![Karlı tren istasyonu](assets/screenshots/world-station.png) |
| Gece yağmuru, gökyüzünde uçan araçlar, ıslak balkon yansıması | İki derinlikli kar yağışı, yanıp sönen demiryolu sinyali |

| Kütüphane (`library`) | Günlük Çekmecesi (`Tab`) |
| :---: | :---: |
| ![Gece kütüphanesi](assets/screenshots/world-library.png) | ![Günlük ve 12 haftalık ısı haritası](assets/screenshots/drawer-analytics.png) |
| Kemerli pencerede yağmur, titreşen mum ışığı, uçuşan toz zerreleri | Dersler, günlük hedef, 12 haftalık ısı haritası, MD/CSV dışa aktarım ve ortam sesi |

### Kompakt Zen Modu (`Z`) ve Braille Terminal (`kadran tui`)

| Zen Modu (`640×360`) | Terminal Kokpiti (`ratatui`) |
| :---: | :---: |
| ![Zen kompakt görünüm](assets/screenshots/zen-hud.png) | ![Braille terminal kronometresi](assets/screenshots/tui-braille.png) |

## Özellikler

- Üç çalışma modu: `Akış` (Flowmodoro 5:1 / 4:1 / 3:1, `35:00` sonrasında `1.25×` mola çarpanı), `Krono` (Rattrapante tur bölme ve ortalama tempo farkı) ve `Pomo` (4. blok sonunda otomatik uzun mola).
- Odak saflığı: `D` tuşuna basıldığında dikkat dağılması kaydedilir, kamp ateşindeki kıvılcımlar rüzgarla yana savrulur ve 30 dakikalık bloklara normalize edilmiş saflık yüzdesi hesaplanır.
- 48 kHz prosedürel DSP ses motoru: diskte hiç WAV veya MP3 dosyası yoktur. `Kamp Ateşi`, `Yağmur`, `Kahverengi`, `40Hz Gama` (200 Hz sol / 240 Hz sağ) ve `Tıkırtı` (eşapman sesi) gerçek zamanlı sentezlenir.
- Gömülü fontlar: `Pixelify Sans` (tam Türkçe karakter desteği) ve `Silkscreen Bold` (dijital sayaç) binary içine gömülüdür.
- Tek binary içinde 4 arayüz: masaüstü GPU uygulaması (`kadran`), Braille noktalı terminal arayüzü (`kadran tui`), Waybar JSON çıktısı (`kadran status --waybar`) ve terminal raporları (`kadran stats`, `kadran export --format md|csv`).
- Veri saklama: oturumlar `~/.local/share/kadran/journal.json` dosyasına atomik olarak yazılır.

## Kurulum

Ubuntu veya Debian için sistem bağımlılıkları:

```bash
sudo apt-get install pkg-config libasound2-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev
```

Derleme ve çalıştırma:

```bash
git clone https://github.com/ilyemir/kadran.git
cd kadran

cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
./target/release/kadran
```

İsteğe bağlı olarak PATH içine kurmak için `cargo install --path .` komutunu çalıştırabilirsiniz.

## Kısayollar

| Tuş | İşlev |
| --- | --- |
| `Boşluk` | Başlat veya duraklat |
| `Tab` | Günlük çekmecesini aç veya kapat |
| `G` | Sonraki piksel dünyasına geç |
| `L` | Tur böl |
| `B` | Kazanılan molaya geç veya odağa dön |
| `D` | Dikkat dağılmasını işaretle |
| `S` / `Enter` | Oturumu kaydet |
| `R` | Kronometreyi sıfırla |
| `M` | Ortam sesini değiştir |
| `1-9` | Hızlı ders seçimi |
| `Z` | Zen kompakt mod (`640×360`) |
| `P` | Pencereyi üstte tut |
| `F1` / `?` | Kısayol penceresi |

## Waybar Entegrasyonu

```jsonc
"custom/kadran": {
  "exec": "kadran status --waybar",
  "interval": 1,
  "return-type": "json",
  "on-click": "kadran"
}
```

## Dosya Yapısı

```text
kadran/
├── DESIGN.md           # Tasarım kararları ve 5 dünya renk tablosu
├── src/
│   ├── main.rs         # CLI alt komutları
│   ├── engine.rs       # Flowmodoro, Rattrapante, Pomodoro ve saflık hesabı
│   ├── pixel_scene.rs  # Gömülü 5 sahne ve gerçek zamanlı animasyon katmanları
│   ├── audio.rs        # 48 kHz prosedürel DSP ses motoru
│   ├── journal.rs      # Atomik JSON günlük, ısı haritası, XP rütbesi, Waybar IPC
│   ├── theme.rs        # 5 dünya paleti ve gömülü pixel font yükleyici
│   ├── gui.rs          # Tam ekran eframe arayüzü ve çekmece
│   └── tui.rs          # ratatui Braille terminal arayüzü
└── assets/
    ├── fonts/          # Pixelify Sans ve Silkscreen Bold (SIL OFL)
    ├── scenes/         # 320x180 16-bit PNG dünyaları
    ├── logo.svg
    ├── logo.png
    └── screenshots/
```

## Lisans

MIT Lisansı. Ayrıntılar için [LICENSE](LICENSE) dosyasına bakın. Gömülü fontlar (`Pixelify Sans`, `Silkscreen`) SIL Open Font License altındadır.
