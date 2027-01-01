## Oyunlar ve trainerlar
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Oyunum kütüphanede görünmüyor</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Kütüphane filtrelerini kontrol et](Games-and-trainers.md#find-a-missing-game), gerekirse **+ Ekle** düğmesiyle oyunun `.exe` dosyasını seç.

</details>

<details>
<summary>Impulse “Oyun bekleniyor” diyor ama oyun zaten açık</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Seçili oyun, mağaza ve sürümün başlattığın oyunla eşleştiğini kontrol et. Bir başlatıcı veya mod yöneticisi açtıysan oyunun ana menüsünü bekle. **İşlem seç** görünürse oyunun kendisini seç.

</details>

<details>
<summary>Oyun güncellemesinden sonra bir hile çalışmıyor</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

[Trainer sürümünü](Games-and-trainers.md#pick-a-wand-trainer) kontrol et. Oyunu yeniden başlat ve yalnızca o hileyi dene. Ardından Impulse kapalıyken aynı trainerı Wand'da veya aynı tabloyu Cheat Engine'de test et. Orada da çalışmıyorsa trainer veya tablo yapımcısına ulaş.

</details>

<details>
<summary>Oyun çöküyor, ses gidiyor veya yanıt vermiyor</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

[Overlay kapalıyken](Overlay.md#turn-off-the-overlay) ve başka hile olmadan [hilesiz başlatmayı](Games-and-trainers.md#start-the-game-first) dene. Trainer sonradan bağlamayı destekliyorsa **Bağla** düğmesine tıklamadan önce ana menüyü bekle.

</details>

<details>
<summary>Kısayollar çalışmıyor</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Bir hile için trainerın çalıştığını kontrol et. **Ayarlar > Kısayol** bölümünü aç ve kısayolların açık olduğundan emin ol. **Nerede çalışır?** ayarı **Oyun içi** ise oyun ön planda olmalıdır. İki hile aynı tuşu paylaşıyorsa [kısayolu değiştir](Hotkeys-and-collections.md).

</details>

<details>
<summary>Overlay görünmüyor</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

**Ayarlar > Overlay > Mod** ayarını ve oyunun **⋯ > Overlay modu** ayarını kontrol et. İkisi de **Kapalı** değilse çerçevesiz pencere modunu ya da [overlay modunu değiştirmeyi](Overlay.md#which-mode-should-i-use) dene.

[Overlay açılıyor ama harita işaretleri görünmüyor](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Bağladıktan sonra oyun kaydetmeyi durduruyor</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Antivirüsünün fidye yazılımı koruma geçmişinde engellenen bir kayıt dosyası olup olmadığına bak. Belirtilen dosya ve uygulamayı not al. Korumayı kapatma ve tüm oyun klasörünü dışlamalara ekleme.

</details>

<details>
<summary>Kaydet açık ama bir değer sürekli sıfırlanıyor</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Başlatmadan önce [Kayıtlı](Hotkeys-and-collections.md#restore-mods-next-time) bölümünü kontrol et. Bazı trainerlar Impulse'un belirli hileleri geri yüklemesine izin vermez. Kaydırıcılar için bunun yerine [değer kısayolu](Hotkeys-and-collections.md#switch-between-two-values) dene.

</details>

## Giriş ve güncellemeler
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse yanlış Wand hesabına bağlandı</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Sürümünde **Ayarlar > Kaynaklar** içinde bir **Wand** sekmesi varsa oradan **Çıkış yap** düğmesine tıkla, ardından istediğin hesapla **Giriş yap**. Wand uygulamasının kendi oturumu açık kalır.

</details>

<details>
<summary>Wand için Google kullandım ve şifrem yok</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Bir Wand şifresi belirlemek için Wand giriş formunda **Şifreni mi unuttun?** seçeneğini seç. Google şifreni girme.

</details>

<details>
<summary>Güvenlik kontrolü veya bileşen indirmesi başarısız oluyor</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Impulse **WebView2 Runtime** eksik derse onu kur ve Impulse'u yeniden aç. İndirme hatasında bağlantını ve **Ayarlar > Genel > Proxy** ayarını kontrol et. Hata sürerse bildirimine tam hata mesajını ve log dosyasını ekle.

</details>

<details>
<summary>Güncelleme indi ama sürüm değişmedi</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Güncellemeler Impulse kapandığında kurulur. Pencereyi kapatmak uygulamayı gizliyorsa sistem tepsisi simgesine sağ tıkla, **Çık** seçeneğini seç ve Impulse'u yeniden aç.

</details>

## Telefon bağlantısı
<!-- en: phone-connection 78501caf -->

- Aynı güvenilir ağı kullan. Misafir Wi-Fi cihazları birbirinden ayırabilir.
- **Uzaktan kontrol > Ağ** altında telefonunun erişebileceği adresi seç. Tailscale için kendi adresini seç.
- Windows Güvenlik Duvarı bağlantıyı engelliyorsa **Güvenlik duvarında izin ver** seçeneğini yalnızca güvenilir bir özel ağda kullan.
- [Yeni bir QR kodu tara](Remote-panel.md). Her kod tek kullanımlıktır ve beş dakikada bir yenilenir.

## İndirdiğin dosyayı doğrula
<!-- en: verify-your-download d663faa2 -->

`Impulse.zip` dosyasını [resmi sürümden](https://github.com/tweak-for-me/impulse/releases/latest) al. Arşivi GitHub Actions derler. [Değiştirilemez bir sürümde](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases) etiket ve dosyalar yayımlandıktan sonra değiştirilemez.

[GitHub CLI](https://cli.github.com/) kuruluysa en son arşivin bulunduğu klasörde şunu çalıştır:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Eşleşme, elinde yayımlanan arşiv olduğunu doğrular. Dosyanın güvenli olduğunu kanıtlamaz ve ayrı indirilen trainerları doğrulamaz. Bir antivirüs uyarısından emin değilsen dosyayı karantinada bırak ve güvenlik sağlayıcısından incelemesini iste.

## Hata bildir
<!-- en: report-a-bug 13fee4da -->

[En son sürümü](https://github.com/tweak-for-me/impulse/releases/latest) kontrol et. Durum çubuğunda **Log > Klasör** yolunu aç ve `impulse.log` dosyasının tamamını [hata bildirimine](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) ekle. Oyun sürümünü, mağazayı, başlatma yöntemini, kullandığın diğer araçları ve sorunu tekrarlama adımlarını yaz.

Eklerde kişisel bilgi olup olmadığını kontrol et. Şifre, belirteç veya eşleştirme kodu paylaşma. [Güvenlik açıklarını gizli olarak bildir](https://github.com/tweak-for-me/impulse/security/policy).
