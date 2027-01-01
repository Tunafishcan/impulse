<!-- en: top f85f7041 -->

एक्सपेरिमेंटल। Flatpak के बजाय अपने डिस्ट्रिब्यूशन का Steam इस्तेमाल करें। Steam को एक बार शुरू करें। `curl` और `unzip`, `python3` या `bsdtar` में से कोई एक इंस्टॉल करें।

## इंस्टॉल करें
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## अपनी सामान्य Proton सेटिंग बनाए रखें
<!-- en: keep-your-usual-proton-settings e175346c -->

**Impulse 0.16.0 चाहिए।** अगर आपने Impulse पहले इंस्टॉल किया था, तो इंस्टॉल कमांड फिर से चलाएँ।

आपको Impulse कम्पैटिबिलिटी टूल या किसी लॉन्च विकल्प की ज़रूरत नहीं है। अपने ऐप मेनू से **Impulse** खोलें या चलाएँ:

```sh
~/.local/bin/impulse-proton attach
```

- **पहले से खेल रहे हैं?** Impulse में गेम चुनें और **अटैच करें** पर क्लिक करें। Impulse सबसे हाल ही में शुरू किए गए गेम जैसा ही Proton वर्शन और प्रीफ़िक्स इस्तेमाल करता है।
- **कोई गेम नहीं चल रहा?** Impulse लाइब्रेरी में कोई Steam गेम चुनें और **लॉन्च + अटैच** पर क्लिक करें। Steam गेम शुरू करता है और Impulse उसके प्रीफ़िक्स में फिर से खुल जाता है।

अगर गेम का अपना लॉन्चर है, तो उसे पहले Steam में शुरू करें। Impulse खोलने से पहले गेम के मेन मेनू तक इंतज़ार करें।

## गेम के साथ Impulse अपने-आप शुरू करें
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Steam रीस्टार्ट करें। गेम पर राइट-क्लिक करें और **Properties** खोलें। **कोई एक** विकल्प चुनें:

- **General > Launch Options:** चुना हुआ Proton वर्शन बनाए रखने के लिए `~/.local/bin/impulse-proton %command%` दर्ज करें।
- **Compatibility:** **Force the use of a specific Steam Play compatibility tool** चालू करें और **Impulse** चुनें।

Steam में गेम शुरू करें। [पहली बार लॉन्च करने](First-launch.md) के निर्देशों का पालन करें। गेम बंद होते ही Impulse भी बंद हो जाता है।

<details>
<summary>सभी Steam गेम के लिए Impulse इस्तेमाल करें</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

**Steam > Settings > Compatibility** में **Default compatibility tool** को **Impulse** पर सेट करें। नेटिव Linux बिल्ड वाले गेम का Windows वर्शन चलाने के लिए गेम की अपनी **Compatibility** सेटिंग में कोई Proton-आधारित टूल चुनें।

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Impulse चुने जाने के साथ Steam Compatibility सेटिंग" width="560">

</details>

<details>
<summary>इंस्टॉलेशन पाथ और अपडेट</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

इंस्टॉलर स्क्रिप्ट को `~/.local/bin` में और Impulse को `~/.local/share/impulse` में रखता है। पहली बार लॉन्च करने पर WebView2 इंस्टॉल होने में कुछ मिनट लग सकते हैं। Impulse खुद को अपडेट करता है। स्क्रिप्ट अपडेट करने के लिए इंस्टॉल कमांड फिर से चलाएँ।

</details>

<details>
<summary>समस्या निवारण</summary>
<!-- en: troubleshooting 6126846b -->

- **कोई गेम नहीं मिला:** जाँचें कि Steam, Proton के ज़रिए Windows वर्शन चला रहा है। जो ट्रेनर खुद गेम शुरू करते हैं, वे Proton पर नहीं चलते।
- **खास Proton वर्शन:** कम्पैटिबिलिटी टूल के रूप में **Impulse** चुनने के बाद गेम के लॉन्च विकल्पों में `IMPULSE_PROTON="Proton 10.0" %command%` सेट करें। ज़रूरत के मुताबिक नाम बदलें।
- **ओवरले उपलब्ध नहीं है:** Proton केवल [इन-गेम](Overlay.md) को सपोर्ट करता है। किसी फ़ोन पर या Steam के ब्राउज़र (**Shift+Tab**) में [रिमोट पैनल](Remote-panel.md) आज़माएँ।
- **वीडियो की जगह रंगीन पट्टियाँ:** `steam steam://unlockh264/` चलाएँ, Steam रीस्टार्ट करें और गेम फिर से लॉन्च करें।
- **NTFS:** Steam टूल एक नया प्रीफ़िक्स `~/.local/share/impulse/compatdata` में ले जा सकता है। exFAT के लिए गेम को Linux ड्राइव पर ले जाएँ।

</details>
