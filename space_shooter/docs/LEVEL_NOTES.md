# SEVİYE TESPİTİ — Nerede Başlıyorsun?

## Kısa cevap

> **Seviyen: "Temel oturmuş, üretim paterni yok" — yani Bevy'de 2. seviye
> (Başlangıç+ / Junior).**

Yani: *öğrenme kapasiten yüksek* (kendi belirsizliklerini doğru tespit ediyorsun,
kod okunabilir, Rust'ın modern pattern'lerini kullanıyorsun), ama şu an
**"bir oyunu baştan sona bitirebilecek"** eşikte değilsin. Kapanmamız gereken
3 boşluk tam olarak bu 10 iterasyonun konuları — yani seri senin için doğru
araç.

---

## Kodundaki kanıtlar (güçlü yönler)

| Ne | Nerede | Yorum |
|---|---|---|
| **Modern Rust** | `let Ok(mut pos) = q.single_mut() else { return }` | `let-else` + `Result` kalıbı; acemi seviyesinde değilsin |
| **Component + Resource ayrımı** | `struct Player`, `struct GridPosition`, `#[derive(Resource)] struct Skor` | ECS'in iki temel kavramını doğru kullanmışsın |
| **Filtreleme** | `With<Player>`, `Without<Enemy>`, `Changed<GridPosition>` | `Changed` filtresi **ileri seviye** bir alışkanlık — gereksiz iş yapmıyorsun |
| **Veri odaklı tasarım** | `grid_to_world()` fonksiyonu, izgara→dünya dönüşümü | "koordinat dönüşümünü ayrı yere al" — doğru içgüdü |
| **Set ile çakışma önleme** | `HashSet<(i32,i32)>` + `random_free_cell` | Spawn çakışmalarını düşünmüşsün |
| **Tekil varlık yönetimi** | `single_mut()` kullanımı | "bu varlık bir tane olmalı" fikri doğru |

**Özetle:** "Bevy ne?" sorusunu geçtin. Sorun bilgi eksikliği değil,
**teknik borç ve üretim alışkanlıkları** eksikliği.

---

## Senin notlarındaki 3 boşluk — bugünkü durum

| Senin notun | Durum | Nerede kapandı |
|---|---|---|
| "Creating Custom components" bilmiyorum | ✅ **Kapatıldı** | `src/components.rs`: `Velocity`, `Radius`, `Health`, `FireCooldown` + marker component'ler |
| "3D MESH / 2D MESH component bilgim yok" | ✅ **Kapatıldı** | `src/player.rs`: `Sprite`, `Transform`, `custom_size`, `Anchor`, z-sırası |
| "HİÇ ASSET KULLANMADIM" | ✅ **Kapatıldı** | `src/assets.rs`: `AssetServer::load`, `Handle<Image>`, `Handle<Font>`, `FontSource` |

> Not: "Custom component bilmiyorum" cevabı aslında eksik değildi — `GridPosition`
> tam da özel bir component'ti. Ama şimdi **birden fazla** özel component var ve
> her biri **farklı bir sisteme veri taşıyor** (`Velocity` → hareket sistemi,
> `Radius` → çarpışma sistemi). Asıl konu bu: component = "hangi sistemin
> hangi veriyle çalışacağı"nın sözleşmesi.

---

## Kalan gerçek boşluklar (bunlar 3-10. iterasyonların konusu)

| # | Eksik | Nerede kapanacak | Neden önemli |
|---|---|---|---|
| 1 | **Despawn mantığı yok** (kodunda hiç `despawn` yok) | ✅ İt.2 (`DespawnQueue`) | Oyun bittikten sonra varlıklar birikiyor → performans düşer |
| 2 | **Kare-bağımsız hareket yok** (`just_pressed` ile adım adım) | ✅ İt.1 (`delta_secs`) | FPS düşse de oyun hızı değişmemeli |
| 3 | **Çarpışma** yok | ✅ İt.2 (`Radius` + `distance`) | Oyunun temel döngüsü |
| 4 | **UI metin** (0.20 API'si) | ✅ İt.2 (`Text` + `TextFont` + `TextColor`) | HUD, menü, skor |
| 5 | **Oyun durumu / menü** yok | ⬜ İt.9 (`bevy_state`) | "oyun bitti / menü" akışı |
| 6 | **Ses** yok | ⬜ İt.9 (`bevy_audio`) | Geri bildirim |
| 7 | **Plugin organizasyonu** yok | ✅ Kısmen (bu proje `ShooterPlugin` ile) | Ölçeklenebilirlik |
| 8 | **Performans alışkanlığı** yok | ⬜ İt.10 | 100+ varlıkta FPS |

---

## Seviye planı

```
Şu an  ──►  İt.1-2  ──►  İt.3-4  ──►  İt.5-6  ──►  İt.7-8  ──►  İt.9-10
  ●            ○           ○           ○           ○           ○
Başlangıç+    Temel        Orta        Orta+       İleri       Üretim
              oyun        düzenli     efekt/      sistem      seviye
                         yapı        veri        tasarımı
```

**10 iterasyon sonunda hedef:** "Kendim sıfırdan 2D oyun yazabilirim,
sistemi plugin'lere bölerim, asset pipeline kurarım, durum makinesi kurarım,
ve performansı düşünürüm."

---

## Kendin test et (10 soru)

Bugünün sonunda şu 10 soruya cevap verebilmelisin. Cevap veremiyorsan o
iterasyonu tekrar et:

1. `Velocity` component'i olmasa hareket nasıl yazılırdı?
2. `delta_secs()` yerine `1.0/60.0` yazsaydım ne olurdu?
3. `Radius` değerini ikiye katlarsam ne değişir?
4. Aynı düşmanı iki mermi aynı karede vurursa puan iki kez artar mı? Neden?
5. `despawn` yerine `Visibility::Hidden` yapsam ne olurdu?
6. `Text` ve `Text2d` farkı ne?
7. `custom_size` yazmazsam sprite ne kadar büyük olur?
8. Font yüklenmezse HUD'da ne görünür?
9. `chain()` yerine sistemleri rastgele sıraya koysam ne bozulur?
10. `Res<Score>` ile `ResMut<Score>` arasındaki fark nedir?

---

## Şu anki durum özeti

| | |
|---|---|
| **Sürüm** | Bevy 0.20.1 (güncel stabil) |
| **Proje** | `space_shooter/` — modüler, 10 iterasyona hazır |
| **Tamamlanan** | İterasyon 1 + 2 (oyuncu, ateş, düşman, çarpışma, skor, HUD, game-over, restart) |
| **Varlıklar** | 41 dosya / 275 KB (Kenney CC0, tam paket 1.06 MB'den seçici çıkarıldı) |
| **Derleme** | `cargo check --all-targets` temiz (uyarısız) |
| **Sıradaki** | İterasyon 3 — dalga (wave) sistemi |
