# 🧠 SUMMARY — Basic Data Structures (Big Picture)

Kita sudah cover (sesuai roadmap.sh):

- Array
- Linked List
- Stack
- Queue
- Hash Table

Sekarang kita jawab **pertanyaan inti DSA**:

> _“Kalau ada problem X, struktur data apa yang masuk akal dan kenapa?”_

---

## 1️⃣ Mental Model Utama (Satu Kalimat per DS)

### Array

> **Data berurutan, akses cepat, jarang geser**

### Linked List

> **Data sering disisipkan/dihapus, tidak peduli posisi**

### Stack

> **Balik urutan, undo, nested logic**

### Queue

> **Antrian adil, pemrosesan bertahap**

### Hash Table

> **Lookup super cepat pakai key**

Kalau kalimat ini nempel, kamu **tidak akan salah pilih DS**.

---

## 2️⃣ Tabel Perbandingan Inti (Wajib Hafal Konsepnya)

| Operasi / DS      | Array  | Linked List | Stack  | Queue  | Hash Table |
| ----------------- | ------ | ----------- | ------ | ------ | ---------- |
| Access by index   | O(1)   | O(n)        | ❌     | ❌     | ❌         |
| Search            | O(n)   | O(n)        | O(n)   | O(n)   | O(1)\*     |
| Insert head       | O(n)   | O(1)        | O(1)   | ❌     | O(1)\*     |
| Insert tail       | O(1)\* | O(n)        | O(1)   | O(1)   | O(1)\*     |
| Delete            | O(n)   | O(1)\*\*    | O(1)   | O(1)   | O(1)\*     |
| Memory efficiency | Tinggi | Rendah      | Tinggi | Sedang | Sedang     |

- \* average case
- \*\* jika node sudah diketahui

---

## 3️⃣ Bahasa Bayi (Intuisi yang Harus Lengket)

### Array

- Rak lurus
- Geser itu mahal
- Ambil pakai nomor cepat

### Linked List

- Gerbong kereta
- Tidak tahu posisi
- Nyambung → murah, cari → mahal

### Stack

- Tumpukan piring
- Terakhir masuk, pertama keluar

### Queue

- Antrian bank
- Datang dulu, dilayani dulu

### Hash Table

- Loker
- Kunci → nomor → ambil cepat

---

## 4️⃣ Real-World Mapping (Ini yang Bikin DSA “Hidup”)

### Backend / System Design

| Kebutuhan Sistem   | Data Structure |
| ------------------ | -------------- |
| Cache user by ID   | HashMap        |
| Pagination result  | Array / Vec    |
| Undo / rollback    | Stack          |
| Job worker         | Queue          |
| Playlist / history | Linked List    |

👉 **Banyak bug production itu salah pilih data structure**, bukan salah logic.

---

## 5️⃣ Rust-Specific Insight (Sangat Penting)

### Array / Vec

- Cache-friendly
- Ownership jelas
- Default choice kalau ragu

### Linked List

- `Box<T>` + `Option<T>`
- Melatih ownership & memory thinking
- Jarang dipakai langsung di real system

### Stack

- `Vec<T>`
- Aman, cepat, simpel

### Queue

- `VecDeque<T>`
- Jangan pakai `Vec` untuk dequeue

### HashMap

- Ownership key/value itu nyata
- Urutan tidak dijamin
- `entry()` adalah senjata utama

---

## 🔜 Next Step (Roadmap Natural)

Sesuai roadmap.sh, setelah **Basic Data Structures**:

### 🔥 **Sorting Algorithms**

Urutan yang masuk akal:

1. Bubble Sort (konsep)
2. Insertion Sort
3. Merge Sort (divide & conquer)
4. Quick Sort

Sorting adalah:

- Gerbang ke algorithmic thinking
- Dasar binary search
- Latihan recursion & ownership
