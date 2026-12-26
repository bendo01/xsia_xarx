//! Interface text in Indonesian and English. Wording follows `web_app/src/i18n/locales/`.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Id,
    En,
}

impl Lang {
    pub fn toggled(self) -> Self {
        match self {
            Self::Id => Self::En,
            Self::En => Self::Id,
        }
    }

    /// Label of the button that switches to the other language.
    pub fn switch_label(self) -> &'static str {
        match self {
            Self::Id => "EN",
            Self::En => "ID",
        }
    }
}

/// One entry per message, so a message cannot exist in only one language.
macro_rules! messages {
    ($($name:ident => ($id:literal, $en:literal),)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Msg { $($name,)* }

        impl Msg {
            #[cfg(test)]
            pub const ALL: &'static [Msg] = &[$(Msg::$name,)*];

            pub fn text(self, lang: Lang) -> &'static str {
                let (id, en) = match self { $(Msg::$name => ($id, $en),)* };
                match lang {
                    Lang::Id => id,
                    Lang::En => en,
                }
            }
        }
    };
}

messages! {
    // sign in
    SignIn => ("Masuk", "Sign in"),
    AppSubtitle => ("Sistem Informasi Akademik", "Academic Information System"),
    Email => ("Email", "Email"),
    EmailPlaceholder => ("nama@kampus.ac.id", "name@campus.ac.id"),
    Password => ("Kata sandi", "Password"),
    Show => ("Tampilkan", "Show"),
    Hide => ("Sembunyikan", "Hide"),
    Processing => ("Memproses...", "Processing..."),
    CredentialsRequired => ("Email dan kata sandi wajib diisi", "Email and password are required"),
    InvalidCredentials => ("Email atau kata sandi tidak valid", "Invalid email or password"),
    // errors and states
    Unreachable => ("Gagal terhubung ke server", "Cannot reach the server"),
    BadResponse => ("Respons server tidak valid", "Invalid server response"),
    Rejected => ("Permintaan ditolak server", "The server rejected the request"),
    Loading => ("Memuat data...", "Loading..."),
    Retry => ("Coba lagi", "Try again"),
    NoData => ("Tidak ada data ditemukan", "No data found"),
    NotAvailableYet => ("Halaman ini belum tersedia di aplikasi desktop.", "This page is not available in the desktop app yet."),
    // shell
    SignOut => ("Keluar", "Sign out"),
    NoRole => ("Tanpa peran", "No role"),
    Save => ("Simpan", "Save"),
    // change password
    ChangePasswordDesc => ("Masukkan kata sandi saat ini dan kata sandi baru Anda.", "Enter your current password and your new password."),
    CurrentPassword => ("Kata Sandi Saat Ini", "Current Password"),
    NewPassword => ("Kata Sandi Baru", "New Password"),
    ConfirmPassword => ("Ulangi Kata Sandi Baru", "Confirm New Password"),
    AllFieldsRequired => ("Semua kolom harus diisi", "All fields are required"),
    PasswordTooShort => ("Kata sandi baru minimal 6 karakter", "New password must be at least 6 characters"),
    PasswordsDoNotMatch => ("Konfirmasi kata sandi tidak cocok", "Passwords do not match"),
    PasswordChanged => ("Kata sandi berhasil diubah", "Password changed successfully"),
    // lists
    Search => ("Cari", "Search"),
    SearchName => ("Cari nama...", "Search name..."),
    SearchStudent => ("Cari NIM / nama mahasiswa...", "Search NIM / student name..."),
    Code => ("Kode", "Code"),
    UnitName => ("Nama Unit", "Unit Name"),
    UnitType => ("Jenis Unit", "Unit Type"),
    Education => ("Jenjang", "Education"),
    ParentUnit => ("Unit Induk", "Parent Unit"),
    SchoolName => ("Asal Sekolah", "School Name"),
    Active => ("Aktif", "Active"),
    Inactive => ("Tidak Aktif", "Inactive"),
    Previous => ("Sebelumnya", "Previous"),
    Next => ("Berikutnya", "Next"),
    PageWord => ("Halaman", "Page"),
    OfWord => ("dari", "of"),
    TotalWord => ("total", "total"),
    StudentNumber => ("NIM", "NIM"),
    Student => ("Mahasiswa", "Student"),
    StudyProgram => ("Program Studi", "Study Program"),
    Status => ("Status", "Status"),
    NoInstitution => ("Institusi untuk peran ini tidak ditemukan.", "No institution was found for this role."),
    // student panel
    NoStudent => ("Tidak ada data mahasiswa untuk akun ini.", "There is no student record for this account."),
    NoActivity => ("Belum ada aktivitas semester.", "No semester activity yet."),
    Semester => ("Semester", "Semester"),
    Credits => ("SKS", "Credits"),
    SemesterGpa => ("IPS", "GPA"),
    TotalCredits => ("SKS total", "Total credits"),
    CumulativeGpa => ("IPK", "CGPA"),
    // courses, advisers, admitted students
    Detail => ("Detail", "Detail"),
    BackToActivities => ("← Kembali ke Aktivitas", "← Back to Activities"),
    Number => ("No", "No"),
    CourseCode => ("Kode MK", "Course Code"),
    CourseTitle => ("Nama Mata Kuliah", "Course Title"),
    Lecturer => ("Dosen Pengampu", "Lecturer"),
    Mark => ("Nilai Angka", "Mark"),
    Grade => ("Nilai Huruf", "Grade"),
    Point => ("Bobot", "Point"),
    LockStatus => ("Status Kunci", "Lock Status"),
    Locked => ("Terkunci", "Locked"),
    Unlocked => ("Terbuka", "Open"),
    NoCourses => ("Belum ada mata kuliah yang diambil di semester ini.", "No courses enrolled in this semester yet."),
    CourseCount => ("Mata Kuliah Terdaftar", "Enrolled Courses"),
    CreditsTaken => ("SKS Semester yang Diambil", "Semester SKS Taken"),
    SemesterGpaLong => ("IPS Semester", "Semester GPA (IPS)"),
    CumulativeGpaLong => ("IPK Kumulatif", "Cumulative GPA (IPK)"),
    AdviserName => ("Dosen Pembimbing Akademik", "Academic Advisor"),
    Nidn => ("NIDN", "NIDN"),
    DecreeNumber => ("SK Penugasan", "Assignment Decree"),
    DecreeDate => ("Tanggal SK", "Decree Date"),
    FullName => ("Nama Lengkap", "Full Name"),
    AdmissionPath => ("Jalur Masuk", "Admission Path"),
    RegistrationDate => ("Tanggal Registrasi", "Registration Date"),
    // lecturer profile
    NoLecturer => ("Tidak ada data dosen yang terhubung dengan akun ini", "No lecturer record is linked to this account"),
    AssignedClasses => ("Kelas yang Ditugaskan", "Assigned Classes"),
    TotalTeachingCredits => ("Total SKS (Kredit)", "Total SKS (Credits)"),
    AcademicRank => ("Jabatan Akademik", "Academic Rank"),
    AcademicGroup => ("Golongan Akademik", "Academic Group"),
    Biodata => ("Biodata", "Biodata"),
    AcademicEmployment => ("Akademik & Kepegawaian", "Academic & Employment"),
    BirthPlaceDate => ("Tempat & Tanggal Lahir", "Birth Place & Date"),
    Gender => ("Jenis Kelamin", "Gender"),
    Religion => ("Agama", "Religion"),
    EmailAddress => ("Alamat Email", "Email Address"),
    PhoneNumber => ("Nomor Telepon", "Phone Number"),
    Nuptk => ("NUPTK", "NUPTK"),
    StudyProgramUnit => ("Program Studi / Unit", "Study Program / Unit"),
    AcademicStatus => ("Status Akademik", "Academic Status"),
    Contract => ("Perjanjian Kontrak", "Contract Agreement"),
    NoHistory => ("Belum ada data", "No records found"),
    DecreeNo => ("Nomor SK", "Decree Number"),
    StartDate => ("Tanggal Mulai", "Start Date"),
    EndDate => ("Tanggal Selesai", "End Date"),
    Present => ("Sekarang", "Present"),
    AcademicYear => ("Tahun Akademik", "Academic Year"),
    TeachingPerYear => ("Total SKS Mengajar per Tahun Akademik", "Total Teaching Credits per Academic Year"),
    NoTeachingYears => ("Belum ada data penugasan perkuliahan dengan Tahun Akademik.", "There is no teaching assignment data with an Academic Year yet."),
    PlannedSessions => ("Sesi Terencana", "Planned Sessions"),
    RealizedSessions => ("Sesi Terealisasi", "Realized Sessions"),
    // teaching classes
    AssignedTeachingClasses => ("Kelas Pengajaran yang Ditugaskan", "Assigned Teaching Classes"),
    SearchClass => ("Cari judul mata kuliah, kode mata kuliah (mis. TIF101), atau kelas...", "Search course title, course code (e.g. TIF101), or class..."),
    AllAcademicYears => ("Semua Tahun Akademik", "All Academic Years"),
    ClearFilters => ("Hapus Filter", "Clear Filters"),
    NoTeachingClasses => ("Kelas Pengajaran Tidak Ditemukan", "No Teaching Classes Found"),
    CourseCodeName => ("Kode & Nama Mata Kuliah", "Course Code & Name"),
    ClassSection => ("Seksi Kelas", "Class Section"),
    TeachingSessions => ("Sesi Mengajar", "Teaching Sessions"),
    Homebase => ("Homebase", "Homebase"),
    // grade sheet
    Grades => ("Nilai", "Grades"),
    GradeSheet => ("Lembar Nilai", "Grade Sheet"),
    BackToClasses => ("← Kembali ke Kelas", "← Back to Classes"),
    NoComponents => ("Kelas ini belum punya komponen nilai.", "This class has no grade components yet."),
    CreateComponents => ("Buat komponen nilai", "Create grade components"),
    NoStudentsInClass => ("Belum ada mahasiswa di kelas ini.", "No students in this class yet."),
    FinalMark => ("Nilai Akhir", "Final Mark"),
    TotalWeight => ("Total bobot", "Total weight"),
    WeightsMustBe100 => ("Total bobot harus 100 sebelum nilai difinalkan.", "The weights must add up to 100 before grades are finalised."),
    ClassLockedByProgram => ("Kelas dikunci program studi; nilai tidak dapat diubah.", "The study program locked this class; grades cannot change."),
    GradesFinal => ("Nilai kelas ini sudah final.", "The grades of this class are final."),
    SaveMarks => ("Simpan nilai", "Save marks"),
    Finalise => ("Finalkan nilai", "Finalise grades"),
    ConfirmFinalise => ("Yakin? Nilai final tidak dapat diubah", "Sure? Final grades cannot change"),
    InvalidMarks => ("Nilai harus angka 0 sampai 100.", "Marks must be numbers from 0 to 100."),
    UnsavedMarks => ("Ada nilai yang belum disimpan.", "Some marks are not saved yet."),
    SavedRows => ("disimpan", "saved"),
    RefusedRows => ("ditolak", "refused"),
    Final => ("Final", "Final"),
    LoadFailed => ("Gagal memuat.", "Failed to load."),
    SeedFailed => ("Gagal membuat komponen nilai.", "Failed to create grade components."),
    SaveMarksFailed => ("Gagal menyimpan nilai.", "Failed to save marks."),
    FinaliseFailed => ("Gagal memfinalkan nilai.", "Failed to finalise grades."),
    // attendance
    Attendance => ("Presensi", "Attendance"),
    Meeting => ("Pertemuan", "Meeting"),
    MidtermShort => ("UTS", "Midterm"),
    FinalExamShort => ("UAS", "Final"),
    Method => ("Metode", "Method"),
    MethodManual => ("Manual", "Manual"),
    MethodQr => ("QR", "QR"),
    MarkAllPresent => ("Hadir semua", "All present"),
    SaveAttendance => ("Simpan presensi", "Save attendance"),
    UnsavedAttendance => ("Ada presensi yang belum disimpan.", "Some attendance is not saved yet."),
    SavedEntries => ("presensi disimpan", "attendance entries saved"),
    AttendanceLocked => ("Kelas terkunci; presensi tidak dapat diubah.", "The class is locked; attendance cannot change."),
    NoMeetings => ("Kelas ini belum punya pertemuan.", "This class has no meetings yet."),
    NoStudentsInMeeting => ("Belum ada mahasiswa di kelas ini.", "No students in this class yet."),
    OpenQr => ("Buka QR", "Open QR"),
    ShowQr => ("Tampilkan QR", "Show QR"),
    CloseQr => ("Tutup QR", "Close QR"),
    QrHint => ("Mahasiswa memindai kode ini dari aplikasinya. Kode berganti otomatis.", "Students scan this code in their app. The code changes by itself."),
    QrOpenElsewhere => ("Sesi QR terbuka. Tampilkan kodenya untuk dipindai.", "A QR session is open. Show its code to be scanned."),
    SaveAttendanceFailed => ("Gagal menyimpan presensi.", "Failed to save attendance."),
    QrFailed => ("Gagal mengelola QR presensi.", "Failed to manage the attendance QR."),
    PrintBlankSheet => ("Cetak lembar kosong", "Print blank sheet"),
    PrintFilledSheet => ("Cetak lembar presensi", "Print attendance sheet"),
    // scan attendance
    ScanAttendance => ("Presensi QR", "QR Attendance"),
    ScanIntro => ("Tempel kode yang ditampilkan dosen, lalu kirim. Kode berganti tiap setengah menit.", "Paste the code your lecturer shows, then send it. The code changes every half minute."),
    ScanPlaceholder => ("Kode presensi", "Attendance code"),
    ScanSend => ("Kirim", "Send"),
    ScanRecorded => ("Presensi tercatat", "Attendance recorded"),
    ScanFailed => ("Presensi gagal.", "Attendance failed."),
    // documents
    PrintKrs => ("Cetak KRS", "Print KRS"),
    PrintKhs => ("Cetak KHS", "Print KHS"),
    PreparingDocument => ("Menyiapkan dokumen...", "Preparing the document..."),
    SavedTo => ("Disimpan di", "Saved to"),
    NotPdf => ("Server tidak mengirim berkas PDF.", "The server did not send a PDF."),
    DialogFailed => ("Dialog simpan tidak dapat dibuka", "The save dialog could not be opened"),
    SaveFailed => ("Berkas tidak dapat disimpan", "The file could not be saved"),
    // enrollment
    AddCourses => ("Tambah / Daftar Mata Kuliah", "Add / Enroll Courses"),
    BackToSemester => ("← Kembali ke Semester", "← Back to Semester"),
    TakenCourses => ("Mata Kuliah Diambil", "Courses Taken"),
    AvailableClasses => ("Kelas Tersedia", "Available Classes"),
    NoClasses => ("Tidak ada kelas yang ditawarkan untuk semester ini.", "No classes are offered for this semester."),
    Take => ("Ambil", "Enroll"),
    Drop => ("Batalkan", "Drop"),
    ConfirmDrop => ("Yakin batalkan?", "Confirm drop?"),
    Refresh => ("Muat ulang", "Refresh"),
    Class => ("Kelas", "Class"),
    Schedule => ("Jadwal", "Schedule"),
    Seats => ("Peserta", "Seats"),
    SemesterLocked => ("Semester terkunci", "Semester locked"),
    ClassIsLocked => ("Kelas terkunci", "Class locked"),
    AlreadyTaken => ("Sudah diambil", "Already taken"),
    CourseAlreadyTaken => ("Mata kuliah sudah diambil", "Course already taken"),
    ClassFull => ("Kelas penuh", "Class full"),
    CreditLimit => ("Melebihi batas SKS", "Credit limit"),
    NotAvailable => ("Tidak tersedia", "Not available"),
    EnrollFailed => ("Gagal mendaftar kelas.", "Failed to enroll class."),
    DropFailed => ("Gagal membatalkan kelas.", "Failed to drop class."),
    Live => ("Langsung", "Live"),
    Offline => ("Terputus", "Offline"),
    // menus
    StudentProfile => ("Dasbor & Profil", "Dashboard & Profile"),
    AcademicAdvisers => ("Dosen Pembimbing Akademik", "Academic Advisers"),
    AcademicActivities => ("Aktivitas Akademik", "Academic Activities"),
    AdmittedStudents => ("Daftar Mahasiswa Diterima", "Admitted Students"),
    LecturerProfile => ("Profil Dosen", "Lecturer Profile"),
    TeachingActivities => ("Aktivitas Mengajar & Kelas", "Teaching Activities & Classes"),
    DepartmentDashboard => ("Dasbor Program Studi", "Department Dashboard"),
    StudentDirectory => ("Direktori Mahasiswa", "Student Directory"),
    StudentActivity => ("Aktivitas Mahasiswa", "Student Activity"),
    LecturerDirectory => ("Direktori Dosen", "Lecturer Directory"),
    CourseDirectory => ("Direktori Mata Kuliah", "Course Directory"),
    CurriculumDirectory => ("Direktori Kurikulum", "Curriculum Directory"),
    ClassCodeDirectory => ("Direktori Kode Kelas", "Class Code Directory"),
    ActivityDirectory => ("Direktori Aktivitas", "Activity Directory"),
    TeachDirectory => ("Direktori Kelas Mengajar", "Teaching Class Directory"),
    GradeDirectory => ("Direktori Skala Nilai", "Grade Scale Directory"),
    AdviserDirectory => ("Pembimbing Akademik", "Academic Advisers"),
    FinalAssignment => ("Tugas Akhir", "Final Assignment"),
    StaffDirectory => ("Direktori Staf", "Staff Directory"),
    FacultiesDepartments => ("Fakultas & Program Studi", "Faculties & Departments"),
    RectStudents => ("Peserta Didik", "Students"),
    RectStudentActivity => ("Aktifitas Peserta Didik", "Student Activity"),
    RectLecturers => ("Tenaga Pendidik", "Lecturer"),
    RectCourses => ("Matakuliah", "Course"),
    RectCurricula => ("Kurikulum", "Curriculum"),
    RectActivityUnit => ("Unit Kegiatan", "Activity Unit"),
    RectClassCodeUnit => ("Unit Kode Kelas", "Class Code Unit"),
    RectTeaching => ("Pengajaran", "Teach Activity"),
    ProspectiveStudents => ("Calon Mahasiswa", "Prospective Students"),
    Employees => ("Pegawai", "Employees"),
    Feeder => ("Feeder", "Feeder"),
    Staff => ("Staf", "Staff"),
    GradeUnit => ("Unit Nilai", "Grade Unit"),
    AdminDashboard => ("Dasbor Administrator", "Administrator Dashboard"),
    Institution => ("Institusi", "Institution"),
    Person => ("Orang", "Person"),
    Location => ("Lokasi", "Location"),
    Literate => ("Literasi", "Literacy"),
    Permissions => ("Hak Akses", "Permissions"),
    Document => ("Dokumen", "Document"),
    FeederPddikti => ("Feeder (PDDikti)", "Feeder (PDDikti)"),
    Agent => ("Agen", "Agent"),
    Preference => ("Preferensi", "Preference"),
    CandidateDashboard => ("Dasbor Calon Mahasiswa", "Candidate Dashboard"),
    Dashboard => ("Dasbor", "Dashboard"),
    ChangePassword => ("Ubah Kata Sandi", "Change Password"),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_has_text_in_both_languages() {
        for &msg in Msg::ALL {
            for lang in [Lang::Id, Lang::En] {
                assert!(!msg.text(lang).trim().is_empty(), "{msg:?} {lang:?}");
            }
        }
        assert_eq!((Msg::SignOut.text(Lang::Id), Msg::SignOut.text(Lang::En)), ("Keluar", "Sign out"));
    }
}
