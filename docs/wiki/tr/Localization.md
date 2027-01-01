## Birkaç etiketi çevir
<!-- en: translate-a-few-labels b945b1cb -->

Dilin listede yoksa mevcut bir dili bilgisayarında çevirebilirsin. İngilizce üzerinde Finceyi nasıl deneyeceğine bakalım.

**Ayarlar > Genel > Dil** bölümünde **English** seç. Önce **Dışa aktar**, ardından **Klasörü aç** düğmesine tıkla.

![Dosya ve yeniden yükleme düğmeleri vurgulanmış English seçili Dil ayarı](images/language.webp)

`en.ftl` dosyasını bir metin düzenleyicide aç. Bu iki satırı bul ve yalnızca `=` işaretinden sonraki metni değiştir:

```ftl
settings-app = Sovellus
language = Kieli
```

Dosyayı UTF-8 olarak kaydet ve **Yeniden yükle** düğmesine tıkla. **Genel** sekmesi artık **Sovellus**, **Dil** ise **Kieli** olarak görünür. **Özel dosya** rozeti Impulse'un dosyayı yüklediğini gösterir.

![Yeniden yükledikten sonra Özel dosya rozetiyle Kieli etiketi](images/translated.webp)

**English** seçili kalsın. Bu işlem Finceyi listeye eklemez. `en.ftl` içinde yalnızca çevirdiğin satırları bırakabilirsin; eksik satırlar yerleşik metni kullanır.

Değişikliklerini geri almak için `en.ftl` dosyasını klasörden taşı ve **Yeniden yükle** düğmesine tıkla.
