## Terjemahkan beberapa label
<!-- en: translate-a-few-labels b945b1cb -->

Jika bahasa Anda belum tersedia, Anda bisa menerjemahkan bahasa yang ada langsung di PC Anda. Berikut contoh mencoba bahasa Finlandia sebagai pengganti teks bahasa Inggris.

Di **Pengaturan > Aplikasi > Bahasa**, pilih **English**. Klik **Ekspor**, lalu **Buka folder**.

![Bahasa diatur ke English dengan tombol file dan muat ulang disorot](images/language.webp)

Buka `en.ftl` di editor teks. Cari dua entri ini dan ubah teks setelah `=` saja:

```ftl
settings-app = Sovellus
language = Kieli
```

Simpan sebagai UTF-8 lalu klik **Muat ulang**. Tab **Aplikasi** kini bertuliskan **Sovellus** dan **Bahasa** bertuliskan **Kieli**. Lencana **Timpa** menandakan Impulse telah memuat file tersebut.

![Label Kieli dengan lencana Timpa setelah dimuat ulang](images/translated.webp)

Biarkan **English** tetap terpilih. Cara ini tidak menambahkan bahasa Finlandia ke daftar. Anda boleh menyimpan entri yang diterjemahkan saja di `en.ftl`; entri yang kosong akan memakai teks bawaan.

Untuk membatalkan perubahan, pindahkan `en.ftl` keluar dari folder tersebut lalu klik **Muat ulang**.
