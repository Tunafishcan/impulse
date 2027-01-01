## Game dan trainer
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Game saya tidak muncul di perpustakaan</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Periksa filter perpustakaan](Games-and-trainers.md#find-a-missing-game), lalu gunakan **+ Tambah** untuk memilih file `.exe` game jika perlu.

</details>

<details>
<summary>Impulse menampilkan “Menunggu game” padahal sudah berjalan</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Pastikan game, toko, dan edisi yang dipilih cocok dengan yang Anda jalankan. Jika Anda membuka peluncur atau manajer mod, tunggu sampai menu utama game muncul. Jika **Pilih proses** muncul, pilih proses game itu sendiri.

</details>

<details>
<summary>Mod tidak berefek setelah pembaruan game</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Cek [versi trainer](Games-and-trainers.md#pick-a-wand-trainer). Mulai ulang game dan coba mod itu saja. Lalu uji trainer yang sama di Wand atau tabel yang sama di Cheat Engine saat Impulse ditutup. Jika tetap gagal di sana, hubungi pembuat trainer atau tabelnya.

</details>

<details>
<summary>Game crash, kehilangan suara, atau tidak merespons</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Coba [mulai tanpa mod](Games-and-trainers.md#start-the-game-first) dengan [overlay nonaktif](Overlay.md#turn-off-the-overlay) dan tanpa mod lain. Jika trainer mendukung penyambungan belakangan, tunggu menu utama sebelum menekan **Hubungkan**.

</details>

<details>
<summary>Hotkey tidak berfungsi</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Untuk mod, pastikan trainer sedang berjalan. Buka **Pengaturan > Hotkey** dan pastikan hotkey aktif. Jika **Berlaku di** diatur ke **Dalam game**, jendela game harus berada di depan. [Ubah hotkey](Hotkeys-and-collections.md) jika dua mod memakai tombol yang sama.

</details>

<details>
<summary>Overlay tidak muncul</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Periksa **Pengaturan > Overlay > Mode** dan **⋯ > Mode overlay** di halaman game. Jika keduanya bukan **Nonaktif**, coba mode jendela tanpa bingkai (borderless windowed) atau [ubah mode overlay](Overlay.md#which-mode-should-i-use).

[Overlay terbuka tetapi pin peta tidak muncul](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Game berhenti menyimpan setelah dihubungkan</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Periksa riwayat perlindungan ransomware pada antivirus Anda untuk melihat apakah penyimpanan game diblokir. Catat nama file dan aplikasi yang disebut. Jangan matikan perlindungan atau mengecualikan seluruh folder game Anda.

</details>

<details>
<summary>Simpan aktif, tetapi nilai terus kembali seperti semula</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Cek daftar [Tersimpan](Hotkeys-and-collections.md#restore-mods-next-time) sebelum menjalankan game. Sebagian trainer tidak mengizinkan Impulse memulihkan mod tertentu. Untuk penggeser, coba gunakan [hotkey nilai](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Masuk dan pembaruan
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse memakai akun Wand yang salah</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Jika versi Anda memiliki tab **Wand** di **Pengaturan > Sumber**, klik **Keluar** di sana, lalu **Masuk** dengan akun yang diinginkan. Aplikasi Wand tetap masuk seperti semula.

</details>

<details>
<summary>Saya masuk ke Wand lewat Google dan tidak punya kata sandi</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Pilih **Lupa kata sandi?** pada formulir masuk Wand untuk membuat kata sandi Wand. Jangan masukkan kata sandi Google Anda.

</details>

<details>
<summary>Pemeriksaan keamanan atau unduhan komponen gagal</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Jika Impulse melaporkan **WebView2 Runtime** tidak ada, instal lalu buka ulang Impulse. Untuk error unduhan, periksa koneksi Anda dan **Pengaturan > Aplikasi > Proxy**. Jika error berlanjut, sertakan pesan lengkap dan log dalam laporan Anda.

</details>

<details>
<summary>Pembaruan sudah diunduh tetapi versi belum berubah</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Pembaruan dipasang saat Impulse ditutup. Jika menutup jendela hanya menyembunyikannya, klik kanan ikon tray dan pilih **Keluar**, lalu buka ulang Impulse.

</details>

## Koneksi ponsel
<!-- en: phone-connection 78501caf -->

- Gunakan jaringan tepercaya yang sama. Wi-Fi tamu bisa memisahkan perangkat.
- Di **Panel remote > Jaringan**, pilih alamat yang dapat dijangkau ponsel Anda. Untuk Tailscale, pilih alamat Tailscale.
- Jika Windows Firewall memblokir koneksi, pakai **Izinkan di firewall** hanya di jaringan pribadi yang tepercaya.
- [Pindai kode QR baru](Remote-panel.md). Tiap kode berlaku sekali dan berganti setiap lima menit.

## Verifikasi unduhan Anda
<!-- en: verify-your-download d663faa2 -->

Unduh `Impulse.zip` dari [rilis resmi](https://github.com/tweak-for-me/impulse/releases/latest). Arsip dibangun oleh GitHub Actions. Pada [rilis yang tidak dapat diubah](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases), tag dan aset tidak dapat diganti setelah dipublikasikan.

Jika [GitHub CLI](https://cli.github.com/) sudah terinstal, jalankan perintah ini di folder tempat arsip terbaru berada:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Hasil cocok memastikan Anda memiliki arsip yang dipublikasikan. Ini tidak membuktikan file aman atau memverifikasi unduhan trainer terpisah. Jika Anda ragu dengan peringatan antivirus, biarkan file dikarantina dan minta vendor keamanan meninjaunya.

## Laporkan bug
<!-- en: report-a-bug 13fee4da -->

Periksa [rilis terbaru](https://github.com/tweak-for-me/impulse/releases/latest). Buka **Log > Folder** di bilah status, lalu lampirkan seluruh file `impulse.log` ke [laporan bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Sertakan versi game, toko, cara menjalankannya, alat lain yang aktif, serta langkah untuk mereproduksi masalah.

Periksa lampiran dari data pribadi. Jangan pernah mengunggah kata sandi, token, atau kode pairing. [Laporkan celah keamanan secara pribadi](https://github.com/tweak-for-me/impulse/security/policy).
