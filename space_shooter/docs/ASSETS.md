# ASSET MANİFESTİ

## Kaynak

| | |
|---|---|
| **Paket** | Kenney — *Space Shooter Redux* (Kenney tarafından yeniden yayınlanan adı: *Space Shooter Remastered*) |
| **Lisans** | **CC0 1.0 Universal** (kamu malı — ticari kullanım dahil serbest, atıf zorunlu değil) |
| **İçerik** | 295+ PNG sprite, 4 arka plan, sprite sheet (PNG + XML), vektör (SVG/SWF), 2 TTF font, 7 ses efekti |
| **Kaynak sayfa** | https://kenney.nl/assets/space-shooter-remastered |
| **İndirilen dosya** | `SpaceShooterRedux.zip` — 1.06 MB (OpenGameArt aynası: https://opengameart.org/content/space-shooter-redux) |
| **Lisans metni** | `assets/kenney/LICENSE.txt` (projede duruyor) |

> İndirme tercihi: Kenney'in kendi sunucusundaki zip bağlantısı bir HTML sayfasına
> yönlendiriyordu; OpenGameArt aynası **doğrudan zip** verdiği ve dosya
> birebir aynı olduğu için o kullanıldı.

## Depolama taktiği (storage tasarrufu)

Paketin tamamı 295 sprite = ~1.06 MB. Oyunun bugünkü hali **41 dosya / 275 KB**
kullanıyor. Kural: **bir sprite'a ihtiyacın olana kadar çıkarma.**

- Şu an kullanılan: **275 KB** (tümünün ~%26'sı)
- İleride lazım olacaklar (5. ve 9. iterasyon): `atlas/sheet.png` (144 KB) +
  `sfx/*.ogg` (35 KB) — zaten indirildi, kuralı bozmuyor
- Kenney'nin `Bonus/` font + sesleri de dahil (toplam ~70 KB) — HUD fontu için
  `kenvector_future.ttf` şart, sesler 9. iterasyon için hazır bekliyor

**Yeni bir sprite lazım olduğunda tek yapman gereken:**
`assets/kenney/` altına kopyala. Adlandırma kuralı: `tür_ad.png` (ör. `enemy_green1.png`).

**Zip'i tekrar çıkarmak istersen** (gerek yok, ama bil):
```powershell
# zip'i $env:TEMP'e indir, sonra sadece istediğin dosyaları çıkar
Add-Type -AssemblyName System.IO.Compression.FileSystem
$z = [System.IO.Compression.ZipFile]::OpenRead("$env:TEMP\SpaceShooterRedux.zip")
[System.IO.Compression.ZipFileExtensions]::ExtractToFile($e, "hedef.png", $true)
```

## Kullanılan dosyalar ve nerede kullanılıyor?

### Yükleme yolu (`src/assets.rs` ve spawn fonksiyonları)

| Dosya | Boyut | Ölçü (piksel) | Kullanan | Kod yolu |
|---|---|---|---|---|
| `bg_dark_purple.png` | 2.8 KB | 256×256 | Arka plan (arena'yı kaplar) | `player.rs::spawn_background` |
| `player_ship_blue.png` | 2.6 KB | 99×75 | Oyuncu gemisi | `player.rs::spawn_player` |
| `enemy_blue1.png` | 3.0 KB | 93×84 | Düşman | `enemy.rs::spawn_enemies` |
| `laser_blue.png` | 0.7 KB | 9×54 | Mermi | `bullet.rs::fire_bullets` |
| `kenvector_future.ttf` | 33 KB | — | HUD fontu | `hud.rs::spawn_hud` |

### İleride kullanılacaklar (hazır durumda)

| Dosya | Ölçü | Hedef iterasyon |
|---|---|---|
| `player_ship_green.png`, `player_ship_orange.png` | ~3 KB | 4 (gemi seçimi) |
| `enemy_blue2.png`, `enemy_green1.png`, `enemy_red1.png` | ~3 KB | 3–4 (düşman çeşitleri) |
| `ufo_blue.png` | 3.0 KB | 4 (yeni düşman tipi) |
| `powerup_star.png`, `powerup_bolt.png`, `powerup_shield.png` | 0.6 KB | 6 (power-up) |
| `explosion_0..5.png` | 0.6 KB | 7 (patlama animasyonu) |
| `laser_green.png`, `laser_red.png` | 0.7 KB | 4/9 (farklı mermi renkleri) |
| `effect_star.png` | 0.3 KB | 7 (parçacık efekti) |
| `ui_life.png` | 0.8 KB | 6/9 (can göstergesi) |
| `numeral0..9.png` | 0.2 KB | 9 (UI skor tabelası) |
| `atlas/sheet.png` + `atlas/sheet.xml` | 166 KB | 5 (SpriteSheet animasyon) |
| `sfx/sfx_laser1.ogg`, `sfx_zap.ogg`, `sfx_lose.ogg` | 35 KB | 9 (ses) |
| `bg_blue.png` | 2.7 KB | 10 (alternatif tema) |

## Sprite'ı ölçekleme (Kenney 99×75, ekranda 64×48)

Kenney sprite'ları büyük çözünürlüklü (99×75). Ekranda küçük görünmeleri için
`custom_size` kullanıyoruz — **oran korunuyor**:

```rust
let mut sprite = Sprite::from_image(asset_server.load("kenney/player_ship_blue.png"));
sprite.custom_size = Some(Vec2::new(64.0, 48.0)); // 99/75 oranı ≈ 64/48
```

Ölçü değiştirirken **oranı koru** (99:75 = 1.32; 64:48 = 1.33 ✓).

## Z ekseni (derinlik)

2D'de hangi sprite'ın üstte çizileceğini `Transform.translation.z` belirler:

| z | Ne |
|---|---|
| `-100` | Arka plan |
| `0` | Düşmanlar |
| `2` | (düşmanlar) |
| `5` | Mermiler |
| `10` | Oyuncu |

Kamera `z = 0`'a bakar; `z` büyük olan **önde** çizilir.

## Lisans notu

CC0 = senin hiçbir şey yapmana gerek yok, ama Kenney'ye "credit" yazmak
(courtesy) iyi davranış. `docs/ASSETS.md` bu notu taşıyor.
