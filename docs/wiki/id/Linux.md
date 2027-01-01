<!-- en: top f85f7041 -->

Masih eksperimental. Gunakan Steam dari distribusi Linux Anda, bukan Flatpak. Jalankan Steam sekali. Instal `curl` dan salah satu dari `unzip`, `python3`, atau `bsdtar`.

## Instalasi
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Pertahankan pengaturan Proton biasa Anda
<!-- en: keep-your-usual-proton-settings e175346c -->

**Membutuhkan Impulse 0.16.0.** Jika Anda sudah pernah menginstal Impulse sebelumnya, jalankan ulang perintah instalasi di atas.

Anda tidak perlu alat kompatibilitas Impulse atau opsi peluncuran apa pun. Buka **Impulse** dari menu aplikasi atau jalankan:

```sh
~/.local/bin/impulse-proton attach
```

- **Game sudah berjalan?** Pilih game tersebut di Impulse lalu klik **Hubungkan**. Impulse menggunakan versi dan prefix Proton yang sama dengan game yang terakhir dijalankan.
- **Belum ada game berjalan?** Pilih game Steam di pustaka Impulse lalu klik **Jalankan + hubungkan**. Steam menjalankan game dan Impulse terbuka kembali di dalam prefix-nya.

Jika game memiliki peluncurnya sendiri, jalankan dulu lewat Steam. Tunggu hingga menu utama game muncul sebelum membuka Impulse.

## Jalankan Impulse otomatis bersama game
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Mulai ulang Steam. Klik kanan game tersebut lalu buka **Properti**. Pilih **salah satu** opsi:

- **Umum > Opsi Peluncuran:** masukkan `~/.local/bin/impulse-proton %command%` untuk mempertahankan versi Proton yang terpilih.
- **Kompatibilitas:** aktifkan **Paksa penggunaan alat kompatibilitas Steam Play tertentu** lalu pilih **Impulse**.

Jalankan game di Steam. Ikuti petunjuk [peluncuran pertama](First-launch.md). Impulse akan tertutup saat game ditutup.

<details>
<summary>Gunakan Impulse untuk semua game Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

Di **Steam > Pengaturan > Kompatibilitas**, atur **Alat kompatibilitas default** ke **Impulse**. Untuk game dengan versi native Linux, pilih alat berbasis Proton pada pengaturan **Kompatibilitas** game tersebut agar menjalankan versi Windows-nya.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Pengaturan Kompatibilitas Steam dengan Impulse terpilih" width="560">

</details>

<details>
<summary>Lokasi instalasi dan pembaruan</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

Installer menempatkan skrip di `~/.local/bin` dan Impulse di `~/.local/share/impulse`. WebView2 mungkin memerlukan beberapa menit untuk diinstal saat peluncuran pertama. Impulse melakukan pembaruan otomatis. Jalankan ulang perintah instalasi untuk memperbarui skrip.

</details>

<details>
<summary>Pemecahan masalah</summary>
<!-- en: troubleshooting 6126846b -->

- **Game tidak terdeteksi:** pastikan Steam menjalankan versi Windows melalui Proton. Trainer yang harus membuka game sendiri tidak berfungsi di Proton.
- **Versi Proton tertentu:** dengan **Impulse** terpilih sebagai alat kompatibilitas, atur opsi peluncuran game menjadi `IMPULSE_PROTON="Proton 10.0" %command%`. Ganti nama versinya sesuai kebutuhan.
- **Overlay tidak tersedia:** Proton hanya mendukung mode [Dalam game](Overlay.md). Coba gunakan [panel remote](Remote-panel.md) di ponsel atau di browser Steam (**Shift+Tab**).
- **Layar warna-warni alih-alih video:** jalankan `steam steam://unlockh264/`, mulai ulang Steam, lalu jalankan game kembali.
- **NTFS:** alat Steam dapat memindahkan prefix baru ke `~/.local/share/impulse/compatdata`. Untuk exFAT, pindahkan game ke drive Linux.

</details>
