## Windows डेस्कटॉप
<!-- en: windows-desktop bdf58a23 -->

[rustup](https://rustup.rs/), MSVC C++ बिल्ड टूल, Windows SDK (`fxc.exe` और `rc.exe`), Node.js 24.15 या नया वर्शन और pnpm इंस्टॉल करें।

[Impulse](https://github.com/tweak-for-me/impulse) और [tweak-ui](https://github.com/tweak-for-me/tweak-ui) को एक ही पेरेंट फ़ोल्डर में क्लोन करें। अगर `Cargo.toml` में `../impulse-overlay` का ज़िक्र है, तो [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) को भी उन्हीं के बगल में क्लोन करें।

Impulse चेकआउट से ये कमांड चलाएँ:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

एग्ज़ीक्यूटेबल फ़ाइल `target\release\Impulse.exe` है। इन-गेम ओवरले की DLL रिलीज़ की तरह ही डाउनलोड होती हैं; अगर आप एग्ज़ीक्यूटेबल के बगल में खुद की DLL रखते हैं, तो उनकी जगह वे इस्तेमाल होती हैं।

फ़ॉर्मैटिंग, Clippy, टेस्ट और पैनल जाँच के लिए रिपॉज़िटरी रूट से `.\scripts\check.ps1` चलाएँ।

## Android रिमोट
<!-- en: android-remote 4d3c78c9 -->

JDK 17 या नया वर्शन और Android SDK Platform 37 इंस्टॉल करें। `ANDROID_HOME` को Android SDK डायरेक्टरी पर सेट करें।

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
