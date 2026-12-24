<p align="center">
  <img src="assets/logo.png" width="96" alt="VIGIL logo" />
</p>

<h1 align="center">VIGIL</h1>

<p align="center">
  HD pixel-art sahneli, hafif Rust ders çalışma kronometresi, Flowmodoro motoru, 6 kanallı prosedürel ses mikseri ve Braille TUI.
</p>

<p align="center">
  <img src="assets/screenshots/vigil-cat.gif" width="48%" alt="VIGIL Cat canlı animasyon" />
  <img src="assets/screenshots/vigil-knight.gif" width="48%" alt="VIGIL Knight canlı animasyon" />
</p>

## Neler Değişti (v0.2.0)

- **Yeni isim:** `KADRAN` artık **`VIGIL`**. Mevcut `~/.local/share/kadran/journal.json` kayıtlarınız ilk açılışta otomatik olarak `~/.local/share/vigil/journal.json` dosyasına taşınır.
- **HD `640x360` pixel art:** Tüm sahneler `320x180` yerine 4 kat daha fazla piksel ve 160 renk paletiyle (`1280x720` pencerede tam `2x`, Zen modda tam `1x` ölçek) yeniden üretildi.
- **5. dünya: Orbit:** Kütüphane yerine yıldız alanı, halkalı gaz devi, canlı CRT telemetri ekranı ve sıcak masa lambası içeren bir gözlem kabini eklendi.
- **Gerçek özne animasyonları:** Yağmur ve kar efektlerinin ötesinde kedinin nefes alması, göz kırpıp uyanması, kulak seğirmesi, kuyruk ve sarmaşık salınımı; şövalyenin nefes alması, çok katmanlı kamp ateşi alevleri ve zırh parıltısı; Night City otoyol trafiği, neon tarama çizgileri ve su birikintisi halkaları; istasyonda tren buharı ve dönüşümlü hemzemin lambası; Orbit kabininde canlı CRT dalgaları, gezegen aurorası ve kayan meteor.
- **6 kanallı ses mikseri:** Kamp ateşi, yağmur, 26 Hz ritmik kedi mırıltısı, derin uğultu, 40 Hz gama binaural ve mekanik tıkırtı kanalları aynı anda karıştırılabilir.
- **Çalışma görev listesi:** Sağ çekmecedeki `Görevler` sekmesi üzerinden görev ekleyin, aktif oturum notu olarak seçin ve tamamladıkça sesli onay alın.

## Özellikler

- **Üç çalışma modu:** Flowmodoro (5:1 mola biriktirme, 35 dk sonrası `1.25x` Derin Akış çarpanı), Pomodoro (50/10 ve 4. döngüde uzun mola) ve Rattrapante turlu klasik kronometre.
- **Tıklanabilir sahneler:** Uyuyan kediye tıklayınca uyanır, mırıldanır ve kalp çıkarır; kamp ateşine tıklayınca kıvılcımlar yükselir; dünyalar arası geçiş yumuşak crossfade ile yapılır.
- **Sıfır dış ses dosyası:** Tüm ortam sesleri ve geçiş çanları `48 kHz` stereo olarak gerçek zamanlı Rust DSP ile üretilir.
- **Günlük ve analiz:** 12 haftalık ısı haritası, ders dağılımı, odak saflığı yüzdesi, seri takibi, şövalye rütbe sistemi, Markdown kopyalama ve CSV dışa aktarma.
- **Terminal ve Waybar desteği:** Ratatui Braille kadran TUI arayüzü, `vigil status --waybar`, `vigil stats` ve `vigil export`.

## Beş HD Pixel-Art Dünyası

| Şövalye (`knight`) | Kedi (`cat`) |
| :---: | :---: |
| ![Şövalye](assets/screenshots/world-knight.png) | ![Kedi](assets/screenshots/world-cat.png) |

| Night City (`cyberpunk`) | İstasyon (`station`) |
| :---: | :---: |
| ![Night City](assets/screenshots/world-cyberpunk.png) | ![İstasyon](assets/screenshots/world-station.png) |

<p align="center">
  <img src="assets/screenshots/world-orbit.png" width="70%" alt="Orbit" />
</p>

## Çekmece, Zen Mod ve Braille TUI

| Görevler & Ses Mikseri | 12 Hafta Isı Haritası |
| :---: | :---: |
| ![Görevler](assets/screenshots/drawer-tasks.png) | ![Isı Haritası](assets/screenshots/drawer-analytics.png) |

| Zen Kompakt (`640x360`) | Braille TUI |
| :---: | :---: |
| ![Zen Mod](assets/screenshots/zen-hud.png) | ![Braille TUI](assets/screenshots/tui-braille.png) |

## Kurulum ve Çalıştırma

Linux bağımlılıkları (Ubuntu/Debian):

```bash
sudo apt install libasound2-dev libxkbcommon-dev libfontconfig1-dev libgl1-mesa-dev
```

Derleme ve başlatma:

```bash
git clone https://github.com/ilyemir/vigil.git
cd vigil
cargo build --release

./target/release/vigil              # HD masaüstü arayüzü
./target/release/vigil tui          # Braille kadran terminal arayüzü
./target/release/vigil status --waybar
./target/release/vigil stats --days 7
./target/release/vigil export --format md --out rapor.md
```

## Kısayollar

| Tuş | İşlev |
| --- | --- |
| `Boşluk` | Başlat / Duraklat |
| `Tab` | Günlük, görev ve ses mikseri paneli |
| `G` | Dünya değiştir (5 tema) |
| `Tıkla` | Sahneyle etkileşim (kedi / ateş / meteor) |
| `L` | Tur böl (Rattrapante) |
| `B` | Kazanılan molaya geç veya odağa dön |
| `D` | Dikkat dağıldı işaretle |
| `S` / `Enter` | Oturumu kaydet |
| `R` | Sıfırla |
| `M` | Ses karışımını değiştir |
| `1` - `9` | Ders seçimi |
| `Z` | Zen kompakt mod (`640x360`) |
| `P` | Her zaman üstte tut |
| `F1` / `?` | Kısayol penceresi |

## Lisans

[MIT](LICENSE)
