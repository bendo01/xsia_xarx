# Pemetaan Rumusan Masalah Disertasi terhadap Risbang Kemdiktisaintek

- **Dokumen rujukan:** [`desertation/proposal_desertasi_version_1.tex`](../desertation/proposal_desertasi_version_1.tex)
- **Acuan resmi:** `https://risbang.kemdiktisaintek.go.id/rumusan-masalah` (*Rumusan Masalah 14 Bidang Strategis dan Pengungkit – Buku 1 dan Buku 2, Peta Jalan Riset Strategis Nasional 2026–2045*)
- **Panduan Ditjen Risbang:** Pilih **1–3 rumusan masalah** yang paling relevan dan dapat didukung dengan kompetensi peneliti, lalu selaraskan melalui alur 5 langkah: *Bidang → Konteks → Fokus → Pertanyaan → Kontribusi*.

---

## Rekomendasi Utama (3 Rumusan Masalah)

### 1. Kode `9.10` — Fragmentasi Data, Tata Kelola, dan Pembiayaan Sistem Pendidikan *(Aspek Masalah Domain)*
- **Bidang Strategis:** Pendidikan
- **Tautan:** `https://risbang.kemdiktisaintek.go.id/rumusan-masalah#rumusan-9-10`
- **Alasan kecocokan:**  
  Cakupan resmi `9.10` secara eksplisit memuat *integrasi sistem informasi pendidikan, interoperabilitas data, penjaminan mutu, akreditasi, ketidaksinkronan regulasi, tata kelola data dan akuntabilitas pendidikan, beban administratif,* serta *perencanaan berbasis bukti*.  
  Hal ini beririsan langsung dengan inti permasalahan pada Latar Belakang (baris 78–106): ketidaksinkronan data antara **SIAKAD** dan **FEEDER PDDikti** (termasuk konteks 367 perguruan tinggi di Provinsi Sulawesi Selatan), kepatuhan terhadap **Permendikbudristek No. 39 Tahun 2025**, serta dukungan pengambilan keputusan bagi pimpinan program studi.

### 2. Kode `6.6` — Belum Optimalnya Pengembangan dan Penerapan AI untuk Sains dan Permasalahan Strategis Nasional *(Aspek Solusi Teknologi)*
- **Bidang Strategis:** Digitalisasi: AI dan Semikonduktor
- **Tautan:** `https://risbang.kemdiktisaintek.go.id/rumusan-masalah#rumusan-6-6`
- **Alasan kecocokan:**  
  Cakupan resmi `6.6` mencakup *applied AI, big data analytics, pengolahan bahasa Indonesia, pemerintah digital, data-driven policy, layanan publik, pendidikan, interoperabilitas, integrasi dengan proses kerja/tata kelola data,* dan *validasi lapangan*.  
  Hal ini memayungi integrasi *probabilistic entity resolution* (Fellegi–Sunter, IndoBERT, classifier ML), deteksi anomali kepatuhan hibrida (*rule-based* + Isolation Forest, LOF, Autoencoder), dan **Retrieval-Augmented Generation (RAG)** berbahasa Indonesia yang dijelaskan pada Bab III (baris 313–352) dan Bab IV (baris 354–449).

### 3. Kode `6.8` — Lemahnya Tata Kelola, Regulasi, Etika, dan Keamanan AI *(Aspek Keandalan, Audit & Kepatuhan AI)*
- **Bidang Strategis:** Digitalisasi: AI dan Semikonduktor
- **Tautan:** `https://risbang.kemdiktisaintek.go.id/rumusan-masalah#rumusan-6-8`
- **Alasan kecocokan:**  
  Cakupan resmi `6.8` memuat *trustworthy AI, human-centered AI, explainability/interpretability, audit algoritma, akuntabilitas keputusan, perlindungan data pribadi/privasi, keamanan model,* dan *pengawasan manusia*.  
  Hal ini selaras dengan fokus *confidence-aware RAG*, evaluasi *faithfulness* (`QAFactEval`, `FactScore`), *citation precision*, anonimisasi data mahasiswa/dosen (baris 367–375), serta *user study* bersama pimpinan program studi sebagai *human-in-the-loop*.

> **Alternatif slot ke-3:** Jika penekanan riset lebih diarahkan ke *pipeline* ETL, kurasi, dan standardisasi dataset akademik dibandingkan tata kelola/*trustworthy AI*, kode `6.8` dapat diganti dengan **`6.7` — Keterbatasan Infrastruktur Data dan Komputasi untuk Pengembangan AI Nasional** (`https://risbang.kemdiktisaintek.go.id/rumusan-masalah#rumusan-6-7`).

---

## Rumusan Masalah Lain yang Bersinggungan Sekunder

| Kode | Bidang | Judul | Catatan Relevansi |
|---|---|---|---|
| `6.7` | Digitalisasi: AI dan Semikonduktor | Keterbatasan Infrastruktur Data dan Komputasi untuk Pengembangan AI Nasional | Relevan pada aspek *kurasi, standardisasi, interoperabilitas,* dan *integrasi dataset*, tetapi tidak kuat mencakup dimensi kepatuhan/RAG. |
| `6.5` | Digitalisasi: AI dan Semikonduktor | Terbatasnya Penguasaan Matematika, Statistika, dan Teknologi Inti AI serta Tingginya Ketergantungan Teknologi Asing | Hanya relevan bila kontribusi utama berupa algoritma inti baru (*uncertainty quantification*, *explainable AI*). Pada Batasan Masalah (baris 142), RAG difokuskan pada integrasi, bukan arsitektur LLM baru. |
| `9.5` | Pendidikan | Belum Optimalnya Pemanfaatan Teknologi Digital dan AI dalam Pendidikan | Fokus utamanya *EdTech* dan pembelajaran (*adaptive learning, intelligent tutoring*), bukan tata kelola data dan kepatuhan pelaporan PDDikti. |
| `11.10` | Hukum dan Sosial | Lemahnya Tata Kelola Demokrasi, Pemerintahan, Kelembagaan, dan Kebijakan Publik | Lebih sesuai apabila sudut pandang riset didominasi ilmu administrasi publik/birokrasi digital. |
| `11.7` | Hukum dan Sosial | Fragmentasi Regulasi dan Rendahnya Kepastian serta Adaptabilitas Hukum | Lebih sesuai apabila fokus riset bergeser ke harmonisasi regulasi/ilmu hukum. |

---

## Pemetaan Bagian Proposal ke Kode Risbang

| Komponen Proposal (`proposal_desertasi_version_1.tex`, baris 107–119) | Kode Risbang Paling Tepat |
|---|---|
| Rumusan 1 — Analisis perbedaan struktur, format, dan kualitas data SIAKAD vs FEEDER PDDikti | `9.10` (pendukung: `6.7`) |
| Rumusan 2 — Evaluasi *probabilistic entity resolution* / *data alignment* konteks akademik Indonesia | `6.6` & `9.10` |
| Rumusan 3 — Model *compliance anomaly detection* hibrida (SKS dosen, daya tampung, masa studi) | `6.6` & `9.10` |
| Rumusan 4 — Integrasi *entity resolution* dan *anomaly detection* dengan RAG berbukti regulasi | `6.6` & `6.8` |
| Rumusan 5 — Pengukuran performa sistem (ER, AUC, *citation precision*, *faithfulness*) | `6.8` |
| Rumusan 6 — Kerangka evaluasi *end-to-end* teknis, regulatif (Permendikbudristek No. 39 Tahun 2025), dan praktis | `9.10` & `6.8` |

---

## Catatan Penyelarasan Proposal

1. **Penentuan 1 bidang utama vs lintas bidang:**  
   Apabila formulir mewajibkan satu bidang utama, pilih **Digitalisasi: AI dan Semikonduktor → `6.6`** (atau **`6.8`** bila menekankan audit/*trustworthy RAG*) sesuai program studi **Doktor Teknik Informatika**, lalu cantumkan **`9.10`** (Bidang **Pendidikan**) sebagai keterkaitan lintas bidang.
2. **Format kalimat Rumusan Masalah:**  
   Pada bagian `1.2 Rumusan Masalah` (baris 107–119), keenam poin saat ini masih ditulis dalam bentuk kalimat aktivitas/tujuan (*"Menganalisis…"*, *"Mengevaluasi…"*, *"Merancang…"*, *"Mengintegrasikan…"*, *"Mengukur…"*, *"Mendesain…"*) sehingga sangat mirip dengan `1.3 Tujuan Penelitian` (baris 120–130). Sesuai panduan 5 langkah Risbang, poin-poin tersebut sebaiknya diturunkan menjadi **pertanyaan penelitian** yang terhubung eksplisit ke kode **`9.10` / `6.6` / `6.8`**.


---

## Audit Temuan Awal terhadap Database `xsia_rust_v1`

- **Tanggal pemeriksaan:** 2 Januari 2027 (read-only; sinkronisasi terakhir `feeder_master`: `2026-12-30`; `ai.chunks` aktif: `2026-10-24`)
- **Database:** `xsia_rust_v1` (`localhost:5432`)
- **Dokumen dibandingkan:** `pdd/TemplateLampiran5FormatProposalPenelitianRev3_benny.docx` (bagian **E.3 Temuan Awal** dan **Gambar 3**)

### Ringkasan Perbandingan

| Temuan di **E.3** | Tertulis di Proposal | Kondisi Aktual di `xsia_rust_v1` | Status |
|---|---|---|---|
| **1. Ketidaksinkronan SKS Mahasiswa** | `562` catatan, `342` mhs unik, sem `20212–20261`, selisih `−6` s.d. `+38` (rata-rata `+2,88`), `31` kasus `>24` SKS (maks `46` vs `2`). *(Sumber: `sks_mismatch_report.csv`, dengan format `Perkuliahan 20252 ...` yang berasal dari tabel internal `academic_student_campaign.student_activities`)* | • `feeder_master.aktifitas_kuliah_mahasiswa`: **0 baris**<br>• `perkuliahan_mahasiswa` (4.128 baris) vs `riwayat_nilai_mahasiswa` (30.932 baris):<br>&nbsp;&nbsp;– Semua ketidakcocokan: **586 catatan** (**532 mhs unik**), sem **`20202–20261`**, selisih **`−24` s.d. `+24`** (rata-rata **`−12,12`**), **46 kasus** `>24` SKS (maks **`47`**), puncak di **`20261` (436)**, `20232` (52), `20251` (46)<br>&nbsp;&nbsp;– Hanya `sks_semester > 0` dan `detail_sks > 0`: **159 catatan** (**136 mhs unik**), sem `20202–20261`, selisih **`−7` s.d. `+23`** (rata-rata **`+6,84`**), **46 kasus** `>24` SKS (maks **`47`**)<br>• `perkuliahan_mahasiswa` vs `kartu_rencana_studi_mahasiswa` (31.132 baris): **673 catatan** (**533 mhs unik**), sem **`20201–20261`**, selisih **`−24` s.d. `+24`** (rata-rata **`−10,05`**), **47 kasus** `>24` SKS (maks **`47`**) | **Tidak sesuai** (beda sumber/snapshot) |
| **2a. Relasi salah prodi `TTN60202` & `TTN60303`** | `matakuliah_kurikulum` **2**, `kelas_kuliah` **9**, `riwayat_nilai_mahasiswa` **179**, `aktifitas_mengajar_dosen` **13**, `nilai_transfer_pendidikan_mahasiswa` **31** | `matakuliah_kurikulum` **2**, `kelas_kuliah` **9**, `riwayat_nilai_mahasiswa` **179**, `aktifitas_mengajar_dosen` **13**, `nilai_transfer_pendidikan_mahasiswa` **31** | **Cocok 100%** |
| **2b. Variasi nama & duplikasi kurikulum** | `PENGANTAR TEKNOLOGI INFORMASI` vs `PENGANTAR TEKNOLOGI & INFORMASI`; `KURIKULUM TK 2023` vs `KURIKULUM TK THN 2023` | Sama persis di DB (ditambah temuan baru: typo **`KURIKUM ARS 2023`** dan 3 kode duplikat lain: `MKWK60104` lintas S1 ARS & S1 TK, `ARS0320RB0321` 2× di S1 ARS, `GZI60206` 2× di S1 Gizi) | **Cocok** (+ temuan baru) |
| **2c. Metadata 8 record `TTN%`** | Status `sudah sync` (12 Nov 2026); `id_kelompok_mata_kuliah` kosong `4/8`; tanggal efektif kosong `7/8` | Status **`belum sync`** (`sync_at 2026-12-30`); `id_kelompok_mata_kuliah = 'A'` (**0/8 kosong**); `tanggal_mulai_efektif = 2020-09-01` (8/8 terisi), `tanggal_selesai_efektif` kosong (**8/8**) | **Tidak sesuai** (sudah berubah di DB) |
| **3. Korpus regulasi & *embedding*** | `>50` dokumen regulasi hierarkis; `intfloat/multilingual-e5-base` (768-d) menggantikan `MiniLM` (384-d) | `ai.chunks` aktif (`deleted_at IS NULL`): **18.058 chunk** `vector(768)` (`source = docling`, `embedding_model = intfloat/multilingual-e5-base`) dari **51 berkas PDF unik** (**53 `chunkable_id`**; 2 PDF terindeks ganda: `Tahun_2014_UU_No_05.pdf` & `Tahun_2023_Permendikbudristek_No_53.pdf`); **268 chunk** `sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2` berstatus *soft-deleted*. Skema `regulation.*` dan `compliance.*` masih **0 baris**. | **Sesuai** (angka dapat dipertajam) |

### Jumlah Baris Tabel Utama `feeder_master` di `xsia_rust_v1`

| Tabel | Jumlah Baris |
|---|---:|
| `feeder_master.mahasiswa` | 784 |
| `feeder_master.dosen` | 83 |
| `feeder_master.matakuliah` | 348 |
| `feeder_master.kurikulum` | 7 |
| `feeder_master.kelas_kuliah` | 1.696 |
| `feeder_master.perkuliahan_mahasiswa` | 4.128 |
| `feeder_master.riwayat_nilai_mahasiswa` | 30.932 |
| `feeder_master.kartu_rencana_studi_mahasiswa` | 31.132 |
| `feeder_master.detail_nilai_perkuliahan_kelas` | 31.104 |
| `feeder_master.aktifitas_mengajar_dosen` | 1.765 |
| `feeder_master.nilai_transfer_pendidikan_mahasiswa` | 2.894 |
| `feeder_master.aktifitas_kuliah_mahasiswa` | 0 |

### Tindak Lanjut yang Disarankan untuk Proposal
1. **Temuan 1 & Gambar 3(a):** Ganti angka lama (`562`/`342` dari `sks_mismatch_report.csv`) dengan angka murni dari skema `feeder_master` — pilih `perkuliahan_mahasiswa` vs `riwayat_nilai_mahasiswa` (**586** total / **159** non-zero) atau vs `kartu_rencana_studi_mahasiswa` (**673**).
2. **Temuan 2c:** Perbarui status sinkronisasi (`belum sync`, `sync_at 2026-12-30`), `id_kelompok_mata_kuliah` (`0/8` kosong), dan `tanggal_selesai_efektif` (`8/8` kosong), serta pertimbangkan menambahkan temuan `MKWK60104`, `ARS0320RB0321`, `GZI60206`, dan typo `KURIKUM ARS 2023`.
3. **Temuan 3:** Sebut angka eksak **18.058 chunk** dari **51 PDF unik** (**53 `chunkable_id`**) dan catat duplikasi indeks pada 2 PDF sebagai bukti nyata kebutuhan *data cleaning*/deduplikasi korpus.
4. **Anonimisasi:** Pertimbangkan menyamarkan kode awalan `TTN` serta nama prodi (`S1 Teknik Keselamatan`, `S1 Gizi`, `S1 Administrasi Rumah Sakit` / `TK`, `GZ`, `ARS`) di **E.3** dan **Gambar 3** agar selaras dengan penyamaran nama institusi menjadi `institusi pendidikan (di luar Universitas Hasanuddin)`.


---

## Audit Tumpukan Perangkat Lunak & Model Lokal (`server/`)

- **Tanggal pemeriksaan:** 2 Januari 2027
- **Sumber rujukan:** `server/Cargo.toml`, `server/models/`, `server/src/services/ai/`, dan `server/src/services/compliance/`
- **Tujuan:** Memastikan seluruh perangkat lunak, modul, dan model yang disebutkan pada proposal (khususnya **D.2**, **E.1**, **E.4**, dan **Gambar 2**) sesuai dengan implementasi aktual.

### Ringkasan Ketersediaan Komponen

| Komponen | Ada di `server/`? | Lokasi / Keterangan Aktual |
|---|:---:|---|
| **Rust + `candle` (`0.11.0`)** | **Ya** | `server/Cargo.toml` (fitur opsional `cuda` untuk akselerasi GPU NVIDIA) |
| **PostgreSQL + `pgvector` (`=0.4.2`)** | **Ya** | `server/Cargo.toml` (`sqlx-postgres`, `postgres-vector`); indeks HNSW `vector_cosine_ops` pada `ai.chunks` |
| **Integrasi `Docling`** | **Ya** | `server/src/services/ai/docling.rs` (membutuhkan biner eksternal `docling` di sistem) |
| **Modul ER Rust mandiri** | **Ya** | `server/src/services/compliance/er/` (`blocking.rs`, `features.rs`, `fellegi_sunter.rs`, `logreg.rs`, `normalize.rs`, `rules.rs`, `metrics.rs`) |
| **Modul Anomaly Detection Rust mandiri** | **Ya** | `server/src/services/compliance/anomaly/` (`iforest.rs`, `lof.rs`, `autoencoder.rs`, `ensemble.rs`, `rules.rs`, `metrics.rs`) |
| **Modul RAG Rust mandiri** | **Ya** | `server/src/services/compliance/rag/` (`retrieve.rs`, `fusion.rs`, `rerank.rs`, `evidence.rs`, `answer.rs`, `eval.rs`) |
| **`intfloat/multilingual-e5-base` (768-d)** | **Ya** | `server/models/multilingual-e5-base/` (`model.safetensors`, ±1,1 GB) — model *embedding* aktif |
| **`paraphrase-multilingual-MiniLM-L12-v2` (384-d)** | **Ya** | Root `server/models/` (`safetensors`, `onnx`, `openvino`) — model *embedding* pembanding |
| **`gemma-3-4b-it` (`Q4_K_M`)** | **Ya** | `server/models/gemma-3-4b-it-Q4_K_M.gguf` (±2,4 GB) — LLM lokal |
| **`qwen2.5-1.5b-instruct` (`Q4_K_M`)** | **Ya** | `server/models/qwen2.5-1.5b-instruct-q4_k_m.gguf` (±1,1 GB) — LLM lokal |
| **`FAISS`** | **Tidak** | Tidak dipakai; digantikan oleh **`pgvector` (indeks HNSW)** |
| **`Splink`** | **Tidak** | Tidak dipakai langsung; hanya menjadi referensi metodologis, implementasi ditulis mandiri dalam Rust |
| **`PyOD`** | **Tidak** | Tidak dipakai langsung; hanya menjadi referensi metodologis, implementasi ditulis mandiri dalam Rust |
| **`IndoBERT`** | **Tidak** | Dihapus dari proposal (tidak ada di repositori; MLM standar kurang optimal dibanding `e5-base`/`MiniLM` tanpa *fine-tuning* berlabel) |

### Catatan Penyelarasan Proposal
1. Sitasi `Splink` `[11]` dan `PyOD` `[17]` tetap dipertahankan sebagai **referensi literatur/metodologis** pada **D.2** dan **Tabel 1 SoTA** agar penomoran daftar pustaka `[1]–[25]` tetap utuh, dengan penegasan eksplisit bahwa implementasi pada prototipe ditulis **mandiri dalam Rust**.
2. Pada **E.1 (Tahap 4)** dan **Gambar 2**, `pgvector/FAISS` telah diganti menjadi **`PostgreSQL/pgvector (HNSW)`**.
3. Pada **E.4 (Fasilitas)**, seluruh daftar perangkat lunak dan model lokal telah mencerminkan isi aktual `server/` (`Rust`, `candle`, `pgvector`, `Docling`, modul ER/Anomali/RAG mandiri, `multilingual-e5-base`, `paraphrase-multilingual-MiniLM-L12-v2`, `gemma-3-4b-it`, dan `qwen2.5-1.5b-instruct`).
