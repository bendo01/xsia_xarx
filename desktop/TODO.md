Status desktop (peran dosen)

Selesai:
- Fase 1c: feed realtime KRS (klien WebSocket di src/services/realtime.rs)
- Fase 2a: profil dosen dan daftar Aktivitas Mengajar & Kelas
- Fase 2b: Nilai per kelas
- Fase 2c: Presensi (pertemuan, daftar hadir, QR berputar, feed realtime meeting:{id}). Tes dan clippy lulus; tampilan GUI belum dicek mata.

Sisa:
- Coba desktop melawan server sungguhan: feed realtime KRS dan presensi belum pernah dicek dengan server hidup.
- GET academic/lecturer/master/lecturers (daftar dosen) belum dibatasi. Isinya nama, bukan kontak.
- Cetak PDF presensi (teach-attendance-print) dan sisi mahasiswa (attendance-scan) belum ada di desktop.
