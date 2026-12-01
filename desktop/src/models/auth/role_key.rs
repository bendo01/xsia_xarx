//! Maps a backend role name (free text, Indonesian or English) to one of the app's roles.
//! Ports `normalizeRoleName` and `isStaffProgramStudi` from `web_app/src/lib/roles.ts`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleKey {
    Administrator,
    Rectorat,
    CourseDepartment,
    Lecturer,
    Student,
    Candidate,
    Other,
}

const PRODI_POSITIONS: &[&str] = &[
    "kepala program studi", "sekertaris program studi", "sekretaris program studi", "staff program studi",
    "staf program studi", "staff prodi", "staf prodi", "kaprodi", "sekprodi",
];
const RECTORAT: &[&str] = &[
    "rektor", "rector", "dekan", "decan", "fakultas", "yayasan", "pimpinan", "biro_administrasi", "pdpt",
    "pengembangan_teknologi_informasi", "sekertaris_rektor", "sekretaris_rektor", "lpti", "bauk",
];
const CANDIDATE: &[&str] = &["kandidat", "candidate", "camaba", "pmb", "applicant", "calon_mahasiswa"];
const STUDENT: &[&str] = &["mahasiswa", "student", "mhs"];
const LECTURER: &[&str] = &["dosen", "lecturer", "pengajar", "instructor", "faculty"];
const COURSE_DEPARTMENT: &[&str] = &[
    "prodi", "jurusan", "kajur", "kaprodi", "sekprodi", "department", "course", "baak", "program_studi",
    "programstudi", "kepala_program_studi", "sekertaris_program_studi", "sekretaris_program_studi",
    "staff_program_studi", "staf_program_studi",
];

fn has_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

impl RoleKey {
    /// The order of the checks matters: "calon mahasiswa" is a candidate, not a student, and
    /// "biro administrasi" belongs to the rectorat, not to the administrator.
    pub fn from_name(name: &str) -> Self {
        let trimmed = name.trim().to_lowercase();
        if has_any(&trimmed, PRODI_POSITIONS) {
            return Self::CourseDepartment;
        }
        let key = trimmed.split(|c: char| c == '-' || c.is_whitespace()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("_");
        if has_any(&key, RECTORAT) {
            Self::Rectorat
        } else if key.contains("admin") {
            Self::Administrator
        } else if has_any(&key, CANDIDATE) {
            Self::Candidate
        } else if has_any(&key, STUDENT) {
            Self::Student
        } else if has_any(&key, LECTURER) {
            Self::Lecturer
        } else if has_any(&key, COURSE_DEPARTMENT) {
            Self::CourseDepartment
        } else {
            Self::Other
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_map_as_in_web_app() {
        use RoleKey::*;
        for (name, expected) in [
            ("Administrator", Administrator),
            ("Dekan Fakultas Teknik", Rectorat),
            ("Biro Administrasi", Rectorat),
            ("Mahasiswa", Student),
            ("Dosen", Lecturer),
            ("Calon Mahasiswa", Candidate),
            ("Kepala Program Studi", CourseDepartment),
            ("Sekretaris  Program-Studi", CourseDepartment),
            ("Kaprodi TI", CourseDepartment),
            ("Staff", Other),
            ("", Other),
        ] {
            assert_eq!(RoleKey::from_name(name), expected, "{name:?}");
        }
    }
}
