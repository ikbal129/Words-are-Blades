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

Proyek **Words are Blades** akan segera memasuki tahap rilis awal dan dijadwalkan rilis pada minggu ini sebagai versi **0.1 Alpha**. 

Saat ini, developer sedang fokus mengerjakan kode untuk **sistem battle**, sementara pengembangan menuju versi *full game* akan memakan waktu lebih panjang karena masih banyak fitur dan konten lanjutan yang perlu disusun secara bertahap.
