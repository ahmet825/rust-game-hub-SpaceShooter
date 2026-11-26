# 10 İTERASYONLUK YOL HARİTASI — Compound Effect Serisi

**Hedef:** Aynı oyunu 10 kez, her seferinde bir öncekini bozmadan üstüne bir sistem
ekleyerek geliştirmek. "Compound effect" = her iterasyonun bir öncekinin üstüne
binebilmesi. Bu yüzden **modüler yapı** şart: her yeni özellik kendi dosyasında,
kendi component'iyle gelir.

> Bugün: **İTERASYON 1 + 2** bitti (aşağıdaki durum).
> Her iterasyon ~45-90 dk. Toplam seri ≈ 10-12 saat.

---

## Ortak ritim (her iterasyonda tekrarlanacak)

1. `git switch -c iter-0N-<özellik>` (veya main'de commit)
2. Yeni sistemi **kendi dosyasına** yaz (`src/<özellik>.rs`)
3. Yeni ayarları `config.rs`'e ekle (sabitleri sistemlere gömme)
4. `cargo run` ile elle test et → kabul kriterleri sağlanıyor mu?
5. `docs/ROADMAP.md`'de o iterasyonu "Bitti" yap
6. Commit mesajı: `iter-0N: <ne eklendi>`

**Kural:** Her iterasyon tek başına çalışır durumda kalmalı. Yeni bir şey
eklerken eski bir şeyi kırma (regresyon yok).

---

## Durum tablosu

| # | İterasyon | Yeni kavram | Durum |
|---|-----------|-------------|-------|
| 1 | Oyuncu + sürekli hareket + ateş | `Velocity`, `Transform`, `Time`, sprite | Tamam |
| 2 | Düşman + çarpışma + skor + HUD | `Radius`, `Res<Score>`, UI `Text`, `FontSource` |  Bekliyor |
| 3 | Dalga (wave) sistemi | `Timer`, sayaçlar, zorluk eğrisi |  Bekliyor |
| 4 | Düşman çeşitleri + farklı AI | enum component, davranış şablonu |  Bekliyor |
| 5 | SpriteSheet animasyon + partikül | `TextureAtlas`, `AnimationState` |  Bekliyor |
| 6 | Power-up sistemi | component yığını, özel component |  Bekliyor |
| 7 | Patlama efekti + ekran sarsıntısı | efekt entity'si, kamera offset |  Bekliyor |
| 8 | Düşman ateşi + oyuncu savunması | karşı-ateş, zırh/hit cooldown |  Bekliyor |
| 9 | Ses + menü + durum makinesi | `bevy_audio`, `bevy_state`, `AppState` |  Bekliyor |
| 10 | Seviye tasarımı + optimizasyon | layout verisi, profiling, final polish |  Bekliyor |

---

## İTERASYON 1 — Oyuncu, sürekli hareket, ateş ✅

**Ne ekliyor:** `src/player.rs`, `src/bullet.rs`, `src/components.rs`

**Kavramlar:**
- `Velocity` (özel component) + `Transform` ayrımı → hız, konum
- `Time::delta_secs()` ile kare-bağımsız hareket
- `ButtonInput::pressed` (basılı tut) vs `just_pressed` (bir kez)
- `Sprite::from_image` + `custom_size` (sprite'ı ölçekleme)
- `AssetServer::load` ile ilk asset okuma

**Kabul kriterleri:**
- [x] WASD + yön tuşları oyuncuyu sürekli hareket ettiriyor
- [x] Çapraz giderken hız artmıyor (normalize)
- [x] Oyuncu ekran dışına çıkmıyor
- [x] Space'e basılı tutulunca otomatik ateş ediyor (cooldown'lu)
- [x] Mermiler yukarı gidiyor, ekrandan çıkınca yok oluyor

**Bittiğinde öğrendiklerin:** velocity tabanlı hareket, cooldown, sprite ölçekleme.

---

## İTERASYON 2 — Düşman, çarpışma, skor, HUD ✅

**Ne ekliyor:** `src/enemy.rs`, `src/collision.rs`, `src/hud.rs`, `src/game_state.rs`

**Kavramlar:**
- `Radius` component'i ile daire-daire çarpışma (fizik motoru yok, kendimiz hesaplıyoruz)
- `Res<Score>` / `ResMut<Score>` ile global sayaç
- UI metin (`Text` + `Node` + `TextFont` + `TextColor`) — **0.20 API'si**
- `is_changed()` ile gereksiz HUD güncellemesini engelleme
- `DespawnQueue` deseni: aynı varlığı iki kez silmek panik yaratır
- `Timer` ile periyodik spawn

**Kabul kriterleri:**
- [x] Düşmanlar üstten doğuyor ve aşağı iniyor
- [x] Mermi düşmana değince düşman yok oluyor, skor artıyor
- [x] Düşman oyuncuya değince can azalıyor, 0 olunca GAME OVER
- [x] HUD skoru canlı gösteriyor (Kenney fontu ile)
- [x] `R` ile oyun sıfırlanıyor

**Bittiğinde öğrendiklerin:** çarpışma mantığı, resource ile iletişim, UI metin, despawn güvenliği.

---

## İTERASYON 3 — Dalga (wave) sistemi ⬜

**Hedef:** Her 20 saniyede yeni dalya; dalgayla birlikte düşman sayısı ve hızı artsın.

**Kavramlar:** `Wave` resource'u, `Timer` + `TimerMode::Repeating`, zorluk eğrisi,
"bir sonraki dalgayı hazırla" ayrımı (spawn anında değil, dalga başında).

**Yeni dosya:** `src/wave.rs`
**Config'e eklenecek:** `wave_interval`, `enemies_per_wave`, `enemy_speed_per_wave`

**Kabul kriterleri:**
- [ ] Dalga sayısı HUD'da görünüyor
- [ ] Her dalgada düşman sayısı artıyor
- [ ] Düşman hızı dalga ilerledikçe artıyor
- [ ] Dalga arası 2 saniye "nefes" var (hazırlık hissi)

---

## İTERASYON 4 — Düşman çeşitleri + farklı davranış ⬜

**Hedef:** 3 tip düşman: düz iniş, sinüs hareket, zigzag.

**Kavramlar:** enum component (`EnemyKind`), davranışı component'e gömmek,
"bileşik davranış" (behavior) deseni.

**Yeni dosya:** `src/enemy_kind.rs`
**Config:** `enemy_weights: Vec<(EnemyKind, f32)>`

**Kabul kriterleri:**
- [ ] Her dalga rastgele ama kontrollü dağılımla düşman üretiyor
- [ ] Üç tip görünür şekilde farklı davranıyor
- [ ] Her tipin HP'si farklı (ağır düşman 3 mermi ister) → `Health` component'i düşmana da

---

## İTERASYON 5 — SpriteSheet animasyon ⬜

**Hedef:** Gemin motoru için `fire00..fire05` animasyonu; düşman ölüm animasyonu.

**Kavramlar:** `TextureAtlas` + `TextureAtlasLayout`, `AnimationState`/`Timer`,
`assets/kenney/atlas/sheet.png` + `sheet.xml` (Kenney'nin kendi atlas'ı hazır!).

**Hazır asset:** `assets/kenney/atlas/sheet.png` (144 KB) + `sheet.xml`

**Kabul kriterleri:**
- [ ] Gemi ateş etmediğinde motoru animasyonla çalışıyor
- [ ] Animasyon atlas'tan doğru kareleri sırayla gösteriyor
- [ ] Animasyon hızı ayarlanabiliyor (config)

---

## İTERASYON 6 — Power-up sistemi ⬜

**Hedef:** Düşman öldürünce %15 ihtimalle düşer: hız, kalkan, çift ateş.

**Kavramlar:** component yığını, "düşen eşya" entity'si, oyuncuya değince etki
uygulama (component ekleme/çıkarma = ECS'in gerçek gücü).

**Hazır asset:** `powerup_star.png`, `powerup_bolt.png`, `powerup_shield.png`

**Kabul kriterleri:**
- [ ] Üç farklı power-up farklı etki veriyor
- [ ] Aktif efekt HUD'da görünüyor
- [ ] Efekt süreli (config'deki süre) ve bitince kalkıyor

---

## İTERASYON 7 — Patlama efekti + ekran sarsıntısı ⬜

**Hedef:** Düşman ölünce patlama animasyonu; oyuncu vurulunca kamera sarsılır.

**Kavramlar:** kısa ömürlü efekt entity'si (kendi zamanlayıcısıyla),
kamera transform offset animasyonu, "efekt = kendini yöneten mini sistem".

**Hazır asset:** `explosion_0..5.png`

**Kabul kriterleri:**
- [ ] Patlama ~0.4 saniye görünüp kayboluyor
- [ ] Kamera sarsıntısı 0.2 sn sürüyor ve azalıyor
- [ ] Sarsıntı oyuncuya bağlı değil (global kamera)

---

## İTERASYON 8 — Düşman ateşi + savunma ⬜

**Hedef:** Düşmanlar da ateş ediyor; oyuncu kalkan (shield) power-up'ı aktifse hasar almıyor.

**Kavramlar:** "düşman mermisi" ayrı component (`EnemyBullet`), çarpışma
filtresi (`Without<EnemyBullet>`), hit-cooldown (frame başına 1 hasar yerine
kısa süreli dokunulmazlık).

**Kabul kriterleri:**
- [ ] Düşman mermileri oyuncuya hasar veriyor
- [ ] Oyuncu ölümsüzlük katsayısına (kısa süre) sahip
- [ ] Kalkan power-up'ı 5 saniye hasarı engelliyor

---

## İTERASYON 9 — Ses + menü + durum makinesi ⬜

**Hedef:** `bevy_audio` özelliğini ekle, başlangıç ekranı + oyun ekranı + game over ekranı.

**Kavramlar:** `bevy_state` (`AppState: Menu / Playing / GameOver`), `StateTransition`,
ses `Asset` + `Audio` component, `bevy_audio` feature'ını Cargo.toml'a ekleme.

**Hazır asset:** `assets/kenney/sfx/sfx_laser1.ogg`, `sfx_zap.ogg`, `sfx_lose.ogg`

**Kabul kriterleri:**
- [ ] Menüden oyuna geçiş çalışıyor
- [ ] Ateş/patlama/game-over sesleri çalıyor
- [ ] Game over ekranında "tekrar oyna" var

---

## İTERASYON 10 — Seviye tasarımı + optimizasyon ⬜

**Hedef:** Elle yerleştirilmiş düşman formasyonları (pattern), performans kontrolü.

**Kavramlar:** layout verisi (struct dizisi), `Query::iter_many`/erken çıkış,
sistem sırası optimizasyonu, `cargo build --release` karşılaştırması.

**Kabul kriterleri:**
- [ ] 3 hazır formasyon var (V, üçgen, dalga)
- [ ] 200+ düşman varken FPS düşmüyor
- [ ] Release build çalışıyor, hedef FPS: 60

---

## BUGÜNKÜ İŞ YÜKÜ (25 Kasım)

**Kapsam:** İTERASYON 1 + 2 (kod hazır → aşağıdaki "elle yap" listesini tamamla)

| Süre | İş | Durum |
|------|-----|-------|
| 0:30 | `cargo run` ile oyunu ilk kez çalıştır, WASD/Space'i dene | ⬜ |
| 0:30 | `src/components.rs`'i oku, `Velocity`/`Radius`'un hangi sistemlerde kullanıldığını bul | ⬜ |
| 0:30 | `config.rs`'den `player_speed`'i 900 yap, farkı gör, geri al | ⬜ |
| 0:30 | `bullet_hits_enemy`'deki `distance(...) <= r1 + r2` satırını bul ve `Radius` değerlerini değiştirerek çarpışma kutusunu büyüt | ⬜ |
| 0:30 | `hud.rs`'deki `Text`/`TextFont`/`TextColor` satırlarını anla, font boyutunu değiştir | ⬜ |
| 0:20 | `assets/kenney/` içinde başka bir sprite'ı (`enemy_green1.png`) `enemy_blue1` yerine dene | ⬜ |
| 0:20 | `git add -A && git commit` → `iter-1-2: hareket + ateş + çarpışma + HUD` | ⬜ |

**Toplam: ~3 saat.** Kalanı: 3. iterasyona başla (dalga sistemi).

**Bugün kapatılacak 3 eksik (senin notlarından):**
1. ✅ Özel component oluşturma → `Velocity`, `Radius`, `Health`, `FireCooldown`
2. ✅ Sprite/2D component bilgisi → `Sprite`, `Transform`, `custom_size`, `Anchor`
3. ✅ Asset kullanımı → `AssetServer::load`, `Handle<Image>`, `Handle<Font>`, `FontSource`
