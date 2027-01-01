<!-- en: top f85f7041 -->

Deneyseldir. Flatpak sürümünü değil, dağıtımının kendi Steam paketini kullan. Steam'i bir kez başlat. `curl` ile birlikte `unzip`, `python3` veya `bsdtar` paketlerinden birini kur.

## Kurulum
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Alıştığın Proton ayarlarını koru
<!-- en: keep-your-usual-proton-settings e175346c -->

**Impulse 0.16.0 gerekir.** Impulse'u daha önce kurduysan kurulum komutunu tekrar çalıştır.

Impulse uyumluluk aracına veya başlatma seçeneklerine ihtiyacın yok. Uygulama menüsünden **Impulse** uygulamasını aç veya şunu çalıştır:

```sh
~/.local/bin/impulse-proton attach
```

- **Oyun zaten açık mı?** Impulse içinde oyunu seç ve **Bağla** düğmesine tıkla. Impulse en son başlatılan oyunla aynı Proton sürümünü ve önekini kullanır.
- **Açık oyun yok mu?** Impulse kütüphanesinde bir Steam oyunu seç ve **Oyun + trainer** düğmesine tıkla. Steam oyunu başlatır ve Impulse aynı önek içinde yeniden açılır.

Oyunun kendi başlatıcısı varsa önce Steam'den onu başlat. Impulse'u açmadan önce oyunun ana menüsünü bekle.

## Impulse'u oyunla otomatik başlat
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Steam'i yeniden başlat. Oyuna sağ tıkla ve **Özellikler** penceresini aç. **Tek bir** seçenek seç:

- **Genel > Başlatma Seçenekleri:** seçili Proton sürümünü korumak için `~/.local/bin/impulse-proton %command%` yaz.
- **Uyumluluk:** **Belirli bir Steam Play uyumluluk aracının kullanılmasını zorla** seçeneğini aç ve **Impulse** seç.

Oyunu Steam'den başlat. [İlk açılış](First-launch.md) yönergelerini izle. Impulse oyunla birlikte kapanır.

<details>
<summary>Impulse'u tüm Steam oyunları için kullan</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

**Steam > Ayarlar > Uyumluluk** bölümünde **Varsayılan uyumluluk aracı** ayarını **Impulse** yap. Yerel Linux sürümü olan oyunlarda Windows sürümünü çalıştırmak için oyunun kendi **Uyumluluk** ayarlarından Proton tabanlı bir araç seç.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Impulse seçili Steam Uyumluluk ayarları" width="560">

</details>

<details>
<summary>Kurulum yolları ve güncellemeler</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

Kurulum, betiği `~/.local/bin` klasörüne, Impulse'u ise `~/.local/share/impulse` klasörüne yerleştirir. İlk açılışta WebView2 kurulumu birkaç dakika sürebilir. Impulse kendini günceller. Betiği güncellemek için kurulum komutunu tekrar çalıştır.

</details>

<details>
<summary>Sorun giderme</summary>
<!-- en: troubleshooting 6126846b -->

- **Oyun algılanmadı:** Steam'in Windows sürümünü Proton ile çalıştırdığından emin ol. Oyunu kendisi başlatması gereken trainerlar Proton altında çalışmaz.
- **Belirli bir Proton sürümü:** uyumluluk aracı olarak **Impulse** seçiliyken oyunun başlatma seçeneklerine `IMPULSE_PROTON="Proton 10.0" %command%` yaz. Adı gerektiği gibi değiştir.
- **Overlay kullanılamıyor:** Proton yalnızca [Oyun içi](Overlay.md) modunu destekler. Telefondan veya Steam tarayıcısından (**Shift+Tab**) [uzaktan kontrolü](Remote-panel.md) dene.
- **Video yerine renk çubukları:** `steam steam://unlockh264/` çalıştır, Steam'i yeniden başlat ve oyunu tekrar aç.
- **NTFS:** Steam aracı yeni bir öneki `~/.local/share/impulse/compatdata` konumuna taşıyabilir. exFAT için oyunu bir Linux diskine taşı.

</details>
