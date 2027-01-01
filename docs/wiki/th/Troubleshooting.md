## เกมและเทรนเนอร์
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>เกมของฉันหายไปจากคลัง</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[ตรวจตัวกรองคลังเกม](Games-and-trainers.md#find-a-missing-game) แล้วใช้ **+ เพิ่ม** เพื่อเลือกไฟล์ `.exe` ของเกมหากจำเป็น

</details>

<details>
<summary>Impulse ขึ้นว่า “รอเกม” ทั้งที่เกมเปิดอยู่แล้ว</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

ตรวจดูว่าเกม ร้านค้า และรุ่นที่เลือกตรงกับที่เปิดอยู่หรือไม่ หากเปิดผ่านลันเชอร์หรือตัวจัดการม็อด ให้รอจนถึงเมนูหลักของเกม หากมีปุ่ม **เลือกโปรเซส** ขึ้นมา ให้เลือกตัวเกมโดยตรง

</details>

<details>
<summary>ม็อดไม่ทำงานหลังเกมอัปเดต</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

ตรวจดู[เวอร์ชันเทรนเนอร์](Games-and-trainers.md#pick-a-wand-trainer) เปิดเกมใหม่แล้วลองเปิดแค่ม็อดนั้นตัวเดียว จากนั้นลองเทรนเนอร์เดียวกันใน Wand หรือตารางเดียวกันใน Cheat Engine โดยปิด Impulse ไว้ หากพังเหมือนกันให้ติดต่อผู้สร้างเทรนเนอร์หรือตาราง

</details>

<details>
<summary>เกมเด้ง เสียงหาย หรือไม่ตอบสนอง</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

ลอง[เปิดเกมโดยไม่ใช้ม็อด](Games-and-trainers.md#start-the-game-first) พร้อม[ปิดโอเวอร์เลย์](Overlay.md#turn-off-the-overlay)และไม่เปิดม็อดอื่น หากเทรนเนอร์รองรับการเชื่อมทีหลัง ให้รอจนถึงเมนูหลักก่อนคลิก **เชื่อม**

</details>

<details>
<summary>กดปุ่มลัดแล้วไม่มีอะไรเกิดขึ้น</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

สำหรับม็อด ให้ตรวจว่าเทรนเนอร์รันอยู่ไหม เปิด **ตั้งค่า > ปุ่มลัด** แล้วตรวจให้แน่ใจว่าเปิดใช้ปุ่มลัดอยู่ หาก **ใช้ได้ใน** ตั้งไว้เป็น **ในเกม** ตัวเกมต้องอยู่ด้านหน้า [เปลี่ยนปุ่มลัด](Hotkeys-and-collections.md)หากมีสองม็อดใช้ปุ่มซ้ำกัน

</details>

<details>
<summary>โอเวอร์เลย์ไม่แสดง</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

ตรวจดู **ตั้งค่า > โอเวอร์เลย์ > โหมด** และ **⋯ > โหมดโอเวอร์เลย์** ของเกมนั้น หากไม่ได้ตั้งเป็น **ปิด** ทั้งคู่ ลองใช้โหมดหน้าต่างไร้ขอบหรือ[เปลี่ยนโหมดโอเวอร์เลย์](Overlay.md#which-mode-should-i-use)

[โอเวอร์เลย์เปิดได้แต่หมุดแผนที่ไม่แสดง](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>เกมเซฟไม่ได้หลังเชื่อมเทรนเนอร์</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

ตรวจประวัติการป้องกันแรนซัมแวร์ของแอนติไวรัสว่ามีการบล็อกการเซฟไหม จดชื่อไฟล์และแอปที่ระบุไว้ อย่าปิดการป้องกันหรือยกเว้นโฟลเดอร์เกมทั้งหมด

</details>

<details>
<summary>เปิด **บันทึก** ไว้แล้ว แต่ค่าก็ยังรีเซ็ตอยู่</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

ตรวจรายการ[ที่บันทึกไว้](Hotkeys-and-collections.md#restore-mods-next-time)ก่อนเปิดเกม เทรนเนอร์บางตัวไม่ให้ Impulse กู้คืนม็อดบางรายการ สำหรับสไลเดอร์ ให้ลองใช้[ปุ่มลัดเปลี่ยนค่า](Hotkeys-and-collections.md#switch-between-two-values)แทน

</details>

## การลงชื่อเข้าใช้และการอัปเดต
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse ดึงบัญชี Wand ผิดบัญชีมาใช้</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

หากเวอร์ชันของคุณมีแท็บ **Wand** ใน **ตั้งค่า > แหล่งที่มา** ให้คลิก **ออกจากระบบ** ที่นั่น แล้ว **ลงชื่อเข้าใช้** ด้วยบัญชีที่ต้องการ ตัวแอป Wand เองจะยังลงชื่อเข้าใช้ไว้ตามเดิม

</details>

<details>
<summary>ใช้บัญชี Google กับ Wand เลยไม่มีรหัสผ่าน</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

เลือก **ลืมรหัสผ่าน?** บนหน้าลงชื่อเข้าใช้ของ Wand เพื่อตั้งรหัสผ่านสำหรับ Wand อย่ากรอกรหัสผ่าน Google ของคุณ

</details>

<details>
<summary>การตรวจสอบความปลอดภัยหรือดาวน์โหลดส่วนประกอบล้มเหลว</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

หาก Impulse แจ้งว่าขาด **WebView2 Runtime** ให้ติดตั้งแล้วเปิด Impulse ใหม่ หากดาวน์โหลดผิดพลาด ให้ตรวจอินเทอร์เน็ตและ **ตั้งค่า > แอป > พร็อกซี** หากยังพบปัญหา ให้แนบข้อความแจ้งเตือนเต็มและไฟล์บันทึกมาในรายงาน

</details>

<details>
<summary>ดาวน์โหลดอัปเดตแล้วแต่เวอร์ชันยังไม่เปลี่ยน</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

การอัปเดตจะติดตั้งตอนปิด Impulse หากการปิดหน้าต่างแค่ซ่อนลงถาดระบบ ให้คลิกขวาที่ไอคอนในถาดแล้วเลือก **ออก** จากนั้นเปิด Impulse ใหม่อีกครั้ง

</details>

## การเชื่อมต่อโทรศัพท์
<!-- en: phone-connection 78501caf -->

- ใช้เครือข่ายที่เชื่อถือได้เดียวกัน Wi-Fi สำหรับแขกอาจแยกอุปกรณ์ออกจากกัน
- ใน **แผงรีโมต > เครือข่าย** ให้เลือกที่อยู่ที่โทรศัพท์เข้าถึงได้ หากใช้ Tailscale ให้เลือกที่อยู่ของ Tailscale
- หาก Windows Firewall บล็อกการเชื่อมต่อ ให้กด **อนุญาตในไฟร์วอลล์** เฉพาะบนเครือข่ายส่วนตัวที่เชื่อถือได้เท่านั้น
- [สแกนโค้ด QR ใหม่](Remote-panel.md) แต่ละโค้ดใช้ได้ครั้งเดียวและเปลี่ยนใหม่ทุกห้านาที

## ตรวจสอบไฟล์ที่ดาวน์โหลด
<!-- en: verify-your-download d663faa2 -->

โหลด `Impulse.zip` จาก[หน้าเผยแพร่อย่างเป็นทางการ](https://github.com/tweak-for-me/impulse/releases/latest) GitHub Actions เป็นตัวสร้างไฟล์นี้ ใน [immutable release](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases) แท็กและไฟล์แนบจะถูกแทนที่ไม่ได้หลังเผยแพร่

เมื่อติดตั้ง [GitHub CLI](https://cli.github.com/) แล้ว ให้รันคำสั่งนี้ในโฟลเดอร์ที่มีไฟล์ล่าสุด:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

หากผลตรงกันแปลว่าคุณมีไฟล์ที่เผยแพร่อย่างเป็นทางการ แต่ไม่ได้ยืนยันว่าไฟล์ปลอดภัย หรือรับรองเทรนเนอร์ที่ดาวน์โหลดแยก หากไม่มั่นใจกับแจ้งเตือนของแอนติไวรัส ให้กักกันไฟล์ไว้แล้วส่งให้ผู้ให้บริการแอนติไวรัสตรวจสอบ

## รายงานบั๊ก
<!-- en: report-a-bug 13fee4da -->

ตรวจดู[เวอร์ชันล่าสุด](https://github.com/tweak-for-me/impulse/releases/latest)ก่อน เปิด **บันทึก > โฟลเดอร์** ในแถบสถานะ แล้วแนบไฟล์ `impulse.log` ตัวเต็มไปกับ[รายงานบั๊ก](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) ระบุเวอร์ชันเกม ร้านค้า วิธีเปิดเกม เครื่องมืออื่นที่ใช้ และขั้นตอนทำให้เกิดปัญหา

ตรวจไฟล์แนบไม่ให้มีข้อมูลส่วนตัว อย่าโพสต์รหัสผ่าน โทเค็น หรือโค้ดจับคู่ [รายงานปัญหาความปลอดภัยแบบส่วนตัว](https://github.com/tweak-for-me/impulse/security/policy)
