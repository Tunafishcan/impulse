<!-- en: top f85f7041 -->

ขั้นทดลอง ใช้ Steam จากดิสทริบิวชันของคุณ ไม่ใช่ Flatpak เปิด Steam หนึ่งครั้งก่อน ติดตั้ง `curl` และเลือกอย่างใดอย่างหนึ่งระหว่าง `unzip`, `python3` หรือ `bsdtar`

## ติดตั้ง
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## ใช้การตั้งค่า Proton เดิมของคุณ
<!-- en: keep-your-usual-proton-settings e175346c -->

**ต้องใช้ Impulse 0.16.0** หากเคยติดตั้ง Impulse มาก่อน ให้รันคำสั่งติดตั้งอีกครั้ง

คุณไม่จำเป็นต้องตั้งเครื่องมือความเข้ากันได้ของ Impulse หรือตัวเลือกการเปิดเกมใดๆ เปิด **Impulse** จากเมนูแอปหรือรัน:

```sh
~/.local/bin/impulse-proton attach
```

- **เปิดเกมอยู่แล้วใช่ไหม** เลือกเกมใน Impulse แล้วคลิก **เชื่อม** Impulse จะใช้เวอร์ชัน Proton และ prefix เดียวกับเกมที่เปิดล่าสุด
- **ยังไม่ได้เปิดเกมใช่ไหม** เลือกเกม Steam ในคลัง Impulse แล้วคลิก **เปิด + เชื่อม** Steam จะเปิดเกมขึ้นมาก่อน แล้ว Impulse จะเปิดใหม่ใน prefix เดียวกัน

หากเกมมีลันเชอร์ของตัวเอง ให้เปิดจาก Steam ก่อน แล้วรอจนเข้าเมนูหลักของเกมค่อยเปิด Impulse

## เปิด Impulse อัตโนมัติพร้อมกับเกม
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

รีสตาร์ท Steam คลิกขวาที่เกมแล้วเปิด **Properties** เลือกเพียง**หนึ่ง**วิธี:

- **General > Launch Options:** กรอก `~/.local/bin/impulse-proton %command%` เพื่อคงเวอร์ชัน Proton ที่เลือกไว้
- **Compatibility:** เปิด **Force the use of a specific Steam Play compatibility tool** แล้วเลือก **Impulse**

เริ่มเกมใน Steam แล้วทำตามขั้นตอน[เปิดใช้งานครั้งแรก](First-launch.md) Impulse จะปิดลงพร้อมกับเกม

<details>
<summary>ใช้ Impulse กับเกม Steam ทั้งหมด</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

ใน **Steam > Settings > Compatibility** ตั้ง **Default compatibility tool** เป็น **Impulse** สำหรับเกมที่มีเวอร์ชัน Linux ในตัว ให้เลือกเครื่องมือแบบ Proton ในหน้า **Compatibility** ของเกมนั้นเองเพื่อรันเวอร์ชัน Windows

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="หน้าตั้งค่าความเข้ากันได้ของ Steam ที่เลือก Impulse ไว้" width="560">

</details>

<details>
<summary>ตำแหน่งติดตั้งและการอัปเดต</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

ตัวติดตั้งจะวางสคริปต์ไว้ที่ `~/.local/bin` และวาง Impulse ไว้ที่ `~/.local/share/impulse` การติดตั้ง WebView2 ตอนเปิดครั้งแรกอาจใช้เวลาไม่กี่นาที Impulse อัปเดตตัวเองได้ ส่วนตัวสคริปต์ให้รันคำสั่งติดตั้งซ้ำเพื่ออัปเดต

</details>

<details>
<summary>การแก้ปัญหา</summary>
<!-- en: troubleshooting 6126846b -->

- **ไม่พบเกม:** ตรวจสอบว่า Steam กำลังรันเวอร์ชัน Windows ผ่าน Proton เทรนเนอร์ที่ต้องเปิดเกมด้วยตัวเองจะใช้บน Proton ไม่ได้
- **ระบุเวอร์ชัน Proton เอง:** เมื่อเลือก **Impulse** เป็นเครื่องมือความเข้ากันได้ ให้ตั้งตัวเลือกการเปิดเกมเป็น `IMPULSE_PROTON="Proton 10.0" %command%` แล้วเปลี่ยนชื่อเวอร์ชันตามต้องการ
- **โอเวอร์เลย์ใช้งานไม่ได้:** บน Proton รองรับเฉพาะโหมด[ในเกม](Overlay.md)เท่านั้น ลองใช้[แผงรีโมต](Remote-panel.md)บนโทรศัพท์หรือในเบราว์เซอร์ของ Steam (**Shift+Tab**)
- **เห็นแถบสีแทนวิดีโอ:** รัน `steam steam://unlockh264/` รีสตาร์ท Steam แล้วเปิดเกมใหม่อีกครั้ง
- **NTFS:** เครื่องมือ Steam สามารถย้าย prefix ใหม่ไปที่ `~/.local/share/impulse/compatdata` ได้ ส่วน exFAT ให้ย้ายเกมไปไว้บนไดรฟ์ Linux

</details>
