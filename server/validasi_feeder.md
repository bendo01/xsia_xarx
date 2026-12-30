# Validasi Feeder DIKTI v4.0.0

## Wajib Sinkronisasi

### Data Mahasiswa

#### Kriteria data bermasalah
- Kesesuaian status pendaftaran dengan SKS yang diakui
- Ketersediaan nilai transfer bagi mahasiswa pindahan atau alih jenjang
- Urutan periode masuk dan periode keluar mahasiswa

#### Tindakan yang disarankan
- Buka detail mahasiswa yang tampil pada hasil validasi
- Perbaiki jumlah SKS diakui pada Histori Pendidikan
- Lengkapi nilai transfer dan koreksi periode masuk atau keluar

### Aktivitas Mahasiswa

#### Kriteria data bermasalah
- IPS atau IPK berada di luar rentang 0,00–4,00
- IPK masih 0,00 ketika IPS semester sudah lebih dari 0,00
- SKS semester dan SKS total masih 0 meskipun KRS pada semester tersebut sudah tersedia

#### Tindakan yang disarankan
- Buka Aktivitas Kuliah Mahasiswa melalui nama pada tabel
- Periksa nilai IPS, IPK, SKS semester, dan SKS total pada semester yang ditampilkan
- Periksa KRS semester tersebut kemudian hitung ulang AKM

### Pengaturan Periode

#### Kriteria data bermasalah
- Ketersediaan pengaturan periode perkuliahan setiap program studi
- Tanggal awal dan akhir periode tidak saling beririsan

#### Tindakan yang disarankan
- Buka Pelengkap lalu Periode Perkuliahan
- Lengkapi program studi yang belum memiliki periode
- Sesuaikan tanggal awal dan akhir perkuliahan

### Mahasiswa Nonregistrasi

#### Kriteria data bermasalah
- Mahasiswa yang belum memiliki riwayat registrasi pendidikan

#### Tindakan yang disarankan
- Buka detail mahasiswa yang tercantum
- Masuk ke Histori Pendidikan
- Tambahkan registrasi atau riwayat pendidikan yang sesuai

### Mahasiswa Ganda

#### Kriteria data bermasalah
- Kemiripan nama, tanggal lahir, tempat lahir, dan nama ibu kandung yang mengindikasikan data ganda

#### Tindakan yang disarankan
- Periksa kedua data mahasiswa secara menyeluruh
- Pertahankan data yang benar
- Hapus data ganda hanya setelah identitasnya dipastikan

### Kelengkapan Mahasiswa

#### Kriteria data bermasalah
- Usia mahasiswa kurang dari 10 tahun
- Tanggal lulus sama dengan atau sebelum tanggal masuk
- Mahasiswa pindahan memiliki SKS diakui tetapi belum memiliki nilai transfer
- Jenis kelamin bukan L atau P
- NIK mahasiswa Indonesia tidak valid

#### Tindakan yang disarankan
- Biodata: koreksi tanggal lahir, jenis kelamin, atau NIK melalui prosedur perubahan data
- Daftar Mahasiswa Lulus/DO: koreksi tanggal lulus
- Histori Pendidikan dan Nilai Transfer: sesuaikan SKS diakui lalu lengkapi mata kuliah transfer

### Mahasiswa email ganda

#### Kriteria data bermasalah
- Alamat email terdaftar dan digunakan sama oleh lebih dari 1 mahasiswa (data ganda)

#### Tindakan yang disarankan
- Buka detail mahasiswa yang tercantum
- Periksa biodata mahasiswa dan pastikan email yang digunakan bersifat unik dan valid untuk setiap mahasiswa
- Perbarui email mahasiswa yang terduplikasi

### Mahasiswa no tlp ganda

#### Kriteria data bermasalah
- Nomor telepon/handphone terdaftar dan digunakan sama oleh lebih dari 1 mahasiswa (data ganda)

#### Tindakan yang disarankan
- Buka detail mahasiswa yang tercantum
- Periksa biodata mahasiswa dan pastikan nomor handphone yang digunakan bersifat unik dan aktif
- Perbarui nomor telepon/handphone mahasiswa yang terduplikasi

### Aktivitas Kuliah

#### Kriteria data bermasalah
- Untuk jenjang D1, D3, D4, dan S1, beban studi mahasiswa pada umumnya tidak lebih dari 24 SKS per semester
- Khusus jenis pendaftaran Peserta Didik Baru (kode 1) jenjang D1, D3, D4, dan S1 pada semester studi 1 dan 2 disarankan tidak lebih dari 20 SKS; hasil validasi hanya berupa peringatan

#### Tindakan yang disarankan
- Buka Aktivitas Kuliah Mahasiswa melalui nama pada tabel
- Periksa semester studi dan jumlah SKS pada AKM
- Sesuaikan KRS atau AKM agar memenuhi batas SKS

### Mata Kuliah

#### Kriteria data bermasalah
- Jumlah SKS tatap muka, praktikum, praktik lapangan, dan simulasi harus sama dengan total SKS mata kuliah
- Total SKS mata kuliah tidak lebih dari 9
- Jumlah seluruh komponen SKS tidak boleh 0

#### Tindakan yang disarankan
- Buka menu Mata Kuliah
- Pilih mata kuliah pada hasil validasi
- Sesuaikan total dan rincian bobot SKS

### Mengajar Dosen

#### Kriteria data bermasalah
- Jumlah realisasi tatap muka dosen tidak lebih dari 18 pertemuan

#### Tindakan yang disarankan
- Buka detail Kelas Perkuliahan
- Pilih dosen pengajar yang tercantum
- Koreksi jumlah realisasi pertemuan

### Periode Perkuliahan

#### Kriteria data bermasalah
- Tanggal awal periode harus sesudah tanggal akhir periode sebelumnya pada program studi yang sama

#### Tindakan yang disarankan
- Buka menu Periode Perkuliahan
- Bandingkan tanggal awal dan akhir antarperiode
- Koreksi periode yang saling beririsan
