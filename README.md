# Words are Blades
## !! Release v0.1 alpha !!💥

Words are Blades adalah game RPG berbasis teks (TUI) bergenre typing yang dibangun menggunakan Rust, Ratatui, dan Crossterm.   Dalam game ini, pemain memilih tingkat kesulitan (Easy, Normal, Hard) dan kelas karakter (Fighter, Mage, Tank, Support, Miner) untuk menghadapi monster acak. Sebelum bertarung, pemain meracik kombinasi skill dari kategori Physical Attack, Magical Attack, dan Tactical Effect dengan perhitungan damage agar cukup untuk menumbangkan HP musuh dalam pertempuran.

### Screenshots
![Tampilan Game](https://github.com/ikbal129/Words-are-Blades/blob/main/assets/screenshots/IMG-20261224-WA0007.jpg)

![Tampilan Game](https://github.com/ikbal129/Words-are-Blades/blob/main/assets/screenshots/IMG-20261224-WA0008.jpg)

![Tampilan Game](https://github.com/ikbal129/Words-are-Blades/blob/main/assets/screenshots/IMG-20261224-WA0009.jpg)

![Tampilan Game](https://github.com/ikbal129/Words-are-Blades/blob/main/assets/screenshots/IMG-20261224-WA0011.jpg)

### Cara Menjalankan

Pastikan **Rust** dan **Cargo** sudah terpasang di perangkat kamu, lalu jalankan langkah berikut dari terminal:

1. **Clone repository**
   ```bash
   git clone https://github.com/ikbal129/Words-are-Blades.git
   cd words-are-blades
   ```

2. **Jalankan Game**
   ```bash
   cargo run
   ```

### Struktur Folder

```text
Words-are-Blades/
├── assets/
│   ├── data/
│   │   ├── monster.json
│   │   └── skills.json
│   └── screenshots/
│       ├── IMG-20261224-WA0007.jpg
│       ├── IMG-20261224-WA0008.jpg
│       ├── IMG-20261224-WA0009.jpg
│       └── IMG-20261224-WA0010.jpg
├── src/
│   ├── ui/
│   │   ├── battleui.rs
│   │   ├── menu.rs
│   │   └── mod.rs
│   ├── utils/
│   │   ├── arrow.rs
│   │   ├── entity.rs
│   │   └── mod.rs
│   ├── app.rs
│   ├── battle.rs
│   ├── crchar.rs
│   ├── main.rs
│   └── setup.rs
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md

```
### Status Pengembangan

Versi 0.1 Alpha untuk Words are Blades kini telah rampung dan siap dirilis dengan alur pemilihan karakter serta sistem battle berbasis giliran yang telah diperkuat oleh delay serangan balik musuh non-blocking, extra turns dari tactical effect, validasi kategori skill, serta pengurangan sisa pakai skill yang aman, sehingga fokus pengembangan kini bergeser ke stabilisasi pasca-rilis dan penambahan fitur serta konten lanjutan secara bertahap menuju versi full game.
