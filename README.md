<div align="center">
  <img src="assets/logo.svg" alt="KADRAN Logo" width="112" height="112" />
  <h1>KADRAN</h1>
  <p><strong>Ultra-hafif Rust ders çalışma kronometresi, Flowmodoro bilişsel odak motoru ve 48 kHz prosedürel DSP ses laboratuvarı.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-Edition_2024-E08A3C?logo=rust&logoColor=white" alt="Rust Edition 2024" />
    <img src="https://img.shields.io/badge/License-MIT-8EC07C" alt="MIT License" />
    <img src="https://img.shields.io/badge/Audio-Zero--Asset_48kHz_DSP-F2B84B" alt="Zero-Asset 48kHz DSP" />
    <img src="https://img.shields.io/badge/Platform-Wayland_%2F_X11_%2B_TUI-7DAEA3" alt="Wayland/X11 + TUI" />
  </p>
</div>

<p align="center">
  <img src="assets/screenshots/obsidyen-akis.png" alt="KADRAN — Obsidyen Bakır teması ve 1.25× Derin Akış modu" width="100%" />
  <br />
  <em>Obsidyen Bakır teması · 38:42.7 Derin Akış (1.25× mola çarpanı) · Rattrapante tur ibresi · Canlı DSP osiloskop</em>
</p>

---

## Arayüz Galerisi

<table>
  <tr>
    <td align="center" width="66%">
      <img src="assets/screenshots/kagit-analiz.png" alt="Kağıt ve Mürekkep teması ve 12 haftalık yoğunluk haritası" width="100%" />
      <br />
      <strong>Kağıt &amp; Mürekkep + 12 Hafta Analiz</strong><br />
      <sub>Gündüz okuma paleti, 12×7 yoğunluk haritası ve 30 günlük ders dağılımı</sub>
    </td>
    <td align="center" width="34%">
      <img src="assets/screenshots/zen-hud.png" alt="Zen Kompakt Mini-HUD modu" width="100%" />
      <br />
      <strong>Zen / Her Zaman Üstte</strong><br />
      <sub>Odak bozmayan kompakt masaüstü HUD (<code>Z</code> / <code>P</code>)</sub>
    </td>
  </tr>
</table>

### Braille Terminal Kokpiti (`kadran tui`)

SSH, `tmux` veya klavye-odaklı terminal çalışma oturumları için tam özellikli dönen **Braille noktalı** analog kadran (`ratatui`):

<p align="center">
  <img src="assets/screenshots/tui-braille.png" alt="KADRAN Braille Terminal Kokpiti" width="92%" />
</p>

---

## Öne Çıkan Özellikler

- **Üç Hassas Çalışma Modu**
  - **AKIŞ (Flowmodoro 5:1 / 4:1 / 3:1):** Derin odağı alarm ile bölmeden yukarı sayar. **35:00** eşiğini aştığınızda **1.25× Derin Akış** mola kazanım çarpanı devreye girer.
  - **KRONOMETRE (Rattrapante):** Çift ibreli analog kadran (ana ibre + adaş tur ibresi) ile soru/konu bazlı bölünmüş turlar ve ortalama tempoya göre yeşil/kehribar fark analizi.
  - **POMODORO (25/5 · 50/10 · 90/20 Ultradian):** 4. odak bloğu sonunda otomatik uzun molaya geçen yapılandırılmış geri sayım.
- **Odak Saflığı (%):** Dikkat dağıldığında `D` ile işaretleyin; kadran üzerinde kırmızı imler belirir ve 30 dakikalık bloklara normalize edilmiş odak saflığı skoru hesaplanır.
- **Sıfır Dosyalı 48 kHz Prosedürel DSP Ses Motoru:** Diskte **0 KB** WAV/MP3 — her şey gerçek zamanlı Rust matematiğiyle sentezlenir:
  - **Pembe Yağmur** (Paul Kellet `1/f` filtre + rezonant damla mikro-vuruşları)
  - **Derin Kahverengi Gürültü** (konuşma maskeleyen Brownian koza)
  - **40 Hz Gama Binaural** (200 Hz sol / 240 Hz sağ kulak)
  - **Mekanik Saat Tıkırtısı** (İsviçre eşapman impulsu)
  - Kronograf buton klikleri, çift tur-bölme sesi ve bronz kase geçiş çanı
- **Canlı 128-Noktalı Osiloskop & Sıfır Boşta CPU:** Yalnızca çalışırken, ses ortamı açıkken veya bildirim gösterilirken yeniden çizilir; beklemede `%0.0` CPU kullanır.
- **Atomik Günlük & Raporlama:** `~/.local/share/kadran/journal.json` içine atomik kayıt, Markdown/CSV dışa aktarım, 12 haftalık yoğunluk haritası ve günlük seri takibi.
- **Dörtlü Arayüz Tek Binary İçinde:**
  - `kadran` → Native GPU masaüstü aracı (`eframe` + `glow`)
  - `kadran tui` → Braille noktalı terminal kokpiti (`ratatui`)
  - `kadran status --waybar` → Linux Waybar/Polybar için `<2 ms` canlı JSON
  - `kadran stats` / `kadran export --format md|csv` → ANSI grafikler ve rapor çıktısı

---

## Kurulum ve Kullanım

### Linux Sistem Bağımlılıkları (Ubuntu / Debian)

```bash
sudo apt-get install pkg-config libasound2-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev
```

### Derleme ve Çalıştırma

```bash
git clone https://github.com/ilyemir/kadran.git
cd kadran

cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release

# Masaüstü uygulamasını başlat
./target/release/kadran

# İsteğe bağlı: ~/.cargo/bin altına kur
cargo install --path .
```

### CLI Komutları

```bash
kadran                          # Native GPU masaüstü uygulaması
kadran tui                      # Braille noktalı terminal kokpiti
kadran status                   # Canlı tek satır durum özeti
kadran status --waybar          # Waybar custom modülü JSON çıktısı
kadran stats --days 14          # 14 günlük ANSI grafik ve ders dağılımı
kadran export --format md       # Markdown raporu (stdout)
kadran export --format csv --out rapor.csv
```

---

## Klavye Kısayolları

| Tuş | İşlev |
|---|---|
| `Boşluk` | Başlat / Duraklat |
| `L` | Rattrapante tur böl |
| `B` | Kazanılan molaya geç / odağa dön |
| `D` | Dikkat dağılmasını işaretle |
| `S` / `Enter` | Oturumu bitir ve kaydet |
| `R` | Kronometreyi sıfırla |
| `1` – `9` | Hızlı ders seçimi |
| `M` | Akustik DSP ses ortamını değiştir |
| `Z` | Zen (kompakt) mod |
| `P` | Her zaman üstte tut |
| `G` | Tema değiştir (Obsidyen / Kağıt) |
| `F1` / `?` | Kısayol penceresini aç/kapat |

---

## Waybar Entegrasyonu

```jsonc
"custom/kadran": {
  "exec": "kadran status --waybar",
  "interval": 1,
  "return-type": "json",
  "on-click": "kadran"
}
```

---

## Mimari

```text
kadran/
├── src/
│   ├── main.rs        # clap CLI, smoke-test ve alt komut yönlendirici
│   ├── engine.rs      # Deterministik zamanlayıcı, Flowmodoro 1.25×, Rattrapante & Saflık %
│   ├── audio.rs       # 48 kHz zero-asset stereo DSP sentezleyici & 128-noktalı osiloskop
│   ├── journal.rs     # Atomik JSON günlük, 12 haftalık ısı haritası, MD/CSV & Waybar IPC
│   ├── theme.rs       # Obsidyen Bakır / Kağıt & Mürekkep paletleri & IBM Plex yükleyici
│   ├── gui.rs         # eframe + glow vektör Rattrapante kadran & masaüstü arayüzü
│   └── tui.rs         # ratatui Braille terminal kokpiti
└── assets/
    ├── logo.svg       # Vektör amblem
    ├── logo.png       # 512×512 PNG amblem
    └── screenshots/   # Gerçek uygulama içi ekran görüntüleri
```

## Lisans

Bu proje [MIT Lisansı](LICENSE) ile lisanslanmıştır.
