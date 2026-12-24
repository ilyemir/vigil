<div align="center">
  <img src="assets/logo.svg" alt="KADRAN Logo" width="96" height="96" />
  <h1>KADRAN</h1>
  <p><strong>Koyu &amp; göz yormayan pixel-art RPG kamp ateşi temalı, ultra-hafif Rust ders çalışma kronometresi, Flowmodoro odak motoru ve 48 kHz prosedürel DSP ses laboratuvarı.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Rust-Edition_2024-F28C38?logo=rust&logoColor=white" alt="Rust Edition 2024" />
    <img src="https://img.shields.io/badge/License-MIT-7BD88F" alt="MIT License" />
    <img src="https://img.shields.io/badge/Theme-Pixel_Art_RPG-F7D053" alt="Pixel Art RPG Theme" />
    <img src="https://img.shields.io/badge/Audio-Zero--Asset_48kHz_DSP-5EEAD4" alt="Zero-Asset 48kHz DSP" />
    <img src="https://img.shields.io/badge/Platform-Wayland_%2F_X11_%2B_TUI-A99EC0" alt="Wayland/X11 + TUI" />
  </p>
</div>

<p align="center">
  <img src="assets/screenshots/kadran-campfire.gif" alt="KADRAN — Canlı pixel-art kamp ateşi ve dinlenen şövalye animasyonu" width="100%" />
  <br />
  <em>Canlı 176×110 pixel-art kamp ateşi dioraması · Gerçek zamanlı titreşen ateş ışığı, yükselen kıvılcımlar, nefes alan şövalye · <code>Pixelify Sans</code> &amp; <code>Silkscreen Bold</code> gömülü fontlar</em>
</p>

---

## Arayüz Galerisi

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/gece-kampi.png" alt="Gece Kampı teması ve 1.25x Derin Akış modu" width="100%" />
      <br />
      <strong>Gece Kampı (Varsayılan)</strong><br />
      <sub>Sıcak kamp ateşi ışığı, <code>KUTSANMIŞ ATEŞ 1.25×</code>, Rattrapante turlar &amp; Şövalye XP seviyesi</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/buyulu-orman.png" alt="Büyülü Orman teması ve 12 haftalık yoğunluk haritası" width="100%" />
      <br />
      <strong>Büyülü Orman + 12 Hafta Analiz</strong><br />
      <sub>Alternatif ay ışıklı zümrüt palet (<code>G</code>), 12×7 yoğunluk haritası &amp; 30 günlük ders dağılımı</sub>
    </td>
  </tr>
</table>

<table>
  <tr>
    <td align="center" width="42%">
      <img src="assets/screenshots/zen-kamp.png" alt="Zen Kompakt Kamp HUD modu" width="100%" />
      <br />
      <strong>Zen / Her Zaman Üstte</strong><br />
      <sub>Dikkat dağıtmayan kompakt kamp modu (<code>Z</code> / <code>P</code>)</sub>
    </td>
    <td align="center" width="58%">
      <img src="assets/screenshots/tui-braille.png" alt="KADRAN Braille Terminal Kokpiti" width="100%" />
      <br />
      <strong>Braille Terminal Kokpiti (<code>kadran tui</code>)</strong><br />
      <sub>SSH &amp; <code>tmux</code> için dönen Braille noktalı analog kadran (<code>ratatui</code>)</sub>
    </td>
  </tr>
</table>

---

## Öne Çıkan Özellikler

- **Canlı &amp; Tepkisel Pixel-Art Kamp Ateşi Dioraması** (`src/pixel_scene.rs`)
  - Sıfır harici görsel dosyası — `176×110` piksellik gece ormanı, Bayer dither gökyüzü, hilal, yanıp sönen yıldızlar, yosunlu harabe ve ateşin yanında dinlenen zırhlı şövalye doğrudan Rust ile gerçek zamanlı çizilir (`TextureOptions::NEAREST`).
  - **Duruma Göre Değişir:** `35:00` sonrası **Kutsanmış Ateş (`1.25×`)** altın-kıvılcım alevine dönüşür; mola sırasında şövalyenin yanında buharı tüten bir kupa belirir; `D` (dikkat dağıldı) basınca rüzgar alevi ve kıvılcımları yana savurur!
- **Oyunsu Şövalye RPG Seviye Sistemi (`Sv.1` → `Sv.6`)**
  - Toplam çalışma saatiniz arttıkça rütbeniz yükselir: *Ateş Yakan → Gece Yolcusu → Kamp Nöbetçisi → Demir İrade → Yıldız Şövalyesi → Efsanevi Bilge*.
- **Gömülü Pixel-Art Tipografi &amp; Göz Yormayan Koyu Paletler**
  - **Pixelify Sans** (tam Türkçe `ğüşıöçĞÜŞİÖÇ` desteği) ve **Silkscreen Bold** (retro dijital sayaç) binary içine gömülüdür — her Linux/masaüstü ortamında aynı net görünüm.
  - **Gece Kampı** (sıcak mor-gece &amp; kamp kehribarı) ve **Büyülü Orman** (ay ışıklı zümrüt-camgöbeği) arasında `G` tuşuyla anında geçiş.
- **Üç Hassas Çalışma Modu**
  - **AKIŞ (Flowmodoro 5:1 / 4:1 / 3:1):** Derin odağı alarm ile bölmeden yukarı sayar; **35:00** eşiğini geçince **1.25×** mola kazanım çarpanı devreye girer.
  - **KRONO (Rattrapante):** Soru/konu bazlı bölünmüş turlar ve ortalama tempoya göre yeşil/kehribar fark analizi.
  - **POMODORO (25/5 · 50/10 · 90/20):** 4. odak bloğunda otomatik uzun mola.
- **Sıfır Dosyalı 48 kHz Prosedürel DSP Ses Motoru**
  - Diskte **0 KB** WAV/MP3 — **Kamp Ateşi** (odun çatırtısı + sıcak ocak uğultusu), **Yağmur** (`1/f` pembe gürültü + damlalar), **Kahverengi**, **40 Hz Gama Binaural** (200 Hz L / 240 Hz R), **Tıkırtı** (İsviçre eşapman), buton klikleri ve bronz kase geçiş çanı tamamen matematikle üretilir.
- **Dörtlü Arayüz Tek Binary İçinde:** `kadran` (GPU masaüstü), `kadran tui` (Braille terminal), `kadran status --waybar` (Waybar JSON), `kadran stats` / `export --format md|csv`.

---

## Kurulum ve Çalıştırma

### Linux Sistem Bağımlılıkları (Ubuntu / Debian)

```bash
sudo apt-get install pkg-config libasound2-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev
```

### Derleme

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
kadran                          # Pixel-art kamp ateşi masaüstü uygulaması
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
| `D` | Dikkat dağılması (ateşe rüzgar vurur!) |
| `S` / `Enter` | Oturumu bitir ve kaydet |
| `R` | Kronometreyi sıfırla |
| `1` – `9` | Hızlı ders seçimi |
| `M` | Akustik DSP ses ortamını değiştir |
| `Z` | Zen (kompakt kamp) mod |
| `P` | Her zaman üstte tut |
| `G` | Tema değiştir (Gece Kampı / Büyülü Orman) |
| `F1` / `?` | Kısayol penceresi |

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
│   ├── main.rs         # clap CLI, smoke-test ve alt komut yönlendirici
│   ├── engine.rs       # Deterministik zamanlayıcı, Flowmodoro 1.25×, Rattrapante & Saflık %
│   ├── pixel_scene.rs  # Gerçek zamanlı 176×110 pixel-art kamp ateşi & şövalye dioraması
│   ├── audio.rs        # 48 kHz prosedürel DSP (Kamp Ateşi, Yağmur, Kahverengi, 40Hz Gama, Tıkırtı)
│   ├── journal.rs      # Atomik JSON günlük, Şövalye XP rütbeleri, 12 haftalık harita & Waybar IPC
│   ├── theme.rs        # Gece Kampı / Büyülü Orman koyu RPG paletleri & gömülü pixel fontlar
│   ├── gui.rs          # eframe + glow masaüstü arayüzü
│   └── tui.rs          # ratatui Braille terminal kokpiti
└── assets/
    ├── fonts/          # Gömülü SIL OFL Pixelify Sans & Silkscreen Bold
    ├── logo.svg        # 16×16 pixel-art kamp ateşi amblemi
    ├── logo.png        # 512×512 PNG amblem
    └── screenshots/    # Canlı GIF ve gerçek uygulama içi ekran görüntüleri
```

## Lisans

Bu proje [MIT Lisansı](LICENSE) ile lisanslanmıştır. Fontlar (`Pixelify Sans`, `Silkscreen`) SIL Open Font License altındadır.
