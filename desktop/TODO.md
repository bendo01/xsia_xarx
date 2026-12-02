Saran saya, urutannya begini:
1. Commit dulu pekerjaan yang menumpuk (disarankan sekarang)
Ada tiga perubahan yang belum di-commit. Sebaiknya dipisah supaya mudah ditinjau dan, kalau perlu, dibatalkan satu per satu:
server: pembatasan akses individu dan dosen (person_scope.rs, handler individual dan lecturers, beserta tesnya). Ini perbaikan keamanan, jadi sebaiknya masuk sendiri.
desktop: profil dosen.
desktop: daftar Aktivitas Mengajar & Kelas.
2. Fase 2b: Nilai per kelas (lanjutan utama)
Ini kebutuhan utama dosen di akhir semester. Di web isinya (grade.tsx dan server/grading.ts):
Komponen nilai dan bobotnya: tambah, ubah, hapus, plus isi default.
Lembar nilai peserta kelas: input nilai per komponen, nilai akhir dan huruf dihitung otomatis.
Simpan dan kunci kelas: setelah dikunci, nilai tidak bisa diubah. Ini sejalan dengan ensure_teach_open yang sudah ada di server.
Sebelum membangun, saya akan memetakan endpoint-nya dan memeriksa apakah sudah dibatasi DataScope, seperti yang kita lakukan untuk endpoint individu dan dosen. Tujuannya supaya dosen hanya bisa mengubah nilai di kelasnya sendiri.
3. Fase 2c: Presensi
Mencakup pertemuan, daftar hadir, QR presensi, dan feed realtime meeting:{id}. Klien WebSocket dari fase 1c bisa dipakai ulang.
4. Sisa kecil yang bisa diselipkan
GET academic/lecturer/master/lecturers (daftar dosen) belum dibatasi. Isinya nama, bukan kontak.
Coba jalankan desktop melawan server sungguhan untuk feed realtime KRS. Ini belum pernah dicek dengan server yang hidup.
Mau saya commit tiga perubahan itu sekarang lalu mulai Fase 2b (Nilai)?
