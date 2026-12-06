//! Which screens each role sees, mirroring `web_app/src/lib/menu.ts`.

use super::auth::RoleKey;
use crate::library::i18n::Msg;

macro_rules! screens {
    ($($screen:ident => $label:ident,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Screen { $($screen,)* }

        impl Screen {
            /// Menu label and page title.
            pub fn label(self) -> Msg {
                match self { $(Self::$screen => Msg::$label,)* }
            }
        }
    };
}

screens! {
    StudentProfile => StudentProfile,
    StudentAdvisers => AcademicAdvisers,
    StudentActivities => AcademicActivities,
    StudentAttendance => ScanAttendance,
    StudentDirectory => AdmittedStudents,
    LecturerProfile => LecturerProfile,
    LecturerTeaching => TeachingActivities,
    DeptDashboard => DepartmentDashboard,
    DeptStudents => StudentDirectory,
    DeptStudentActivities => StudentActivity,
    DeptLecturers => LecturerDirectory,
    DeptCourses => CourseDirectory,
    DeptCurricula => CurriculumDirectory,
    DeptClassCodes => ClassCodeDirectory,
    DeptActivities => ActivityDirectory,
    DeptTeaching => TeachDirectory,
    DeptGrades => GradeDirectory,
    DeptAdvisers => AdviserDirectory,
    DeptFinalAssignments => FinalAssignment,
    DeptStaff => StaffDirectory,
    RectUnits => FacultiesDepartments,
    RectStudents => RectStudents,
    RectStudentActivities => RectStudentActivity,
    RectLecturers => RectLecturers,
    RectCourses => RectCourses,
    RectCurricula => RectCurricula,
    RectActivities => RectActivityUnit,
    RectClassCodes => RectClassCodeUnit,
    RectTeaching => RectTeaching,
    RectCandidates => ProspectiveStudents,
    RectEmployees => Employees,
    RectFeeder => Feeder,
    RectStaff => Staff,
    RectGrades => GradeUnit,
    AdminDashboard => AdminDashboard,
    AdminInstitution => Institution,
    AdminPerson => Person,
    AdminLocation => Location,
    AdminLiterate => Literate,
    AdminPermissions => Permissions,
    AdminDocument => Document,
    AdminFeeder => FeederPddikti,
    AdminAgent => Agent,
    AdminPreference => Preference,
    CandidateDashboard => CandidateDashboard,
    Dashboard => Dashboard,
    ChangePassword => ChangePassword,
}

/// The role's screens in menu order. The first is its home; the last is always change password.
pub fn menu(role: RoleKey) -> &'static [Screen] {
    use Screen::*;
    match role {
        RoleKey::Student => &[StudentProfile, StudentAdvisers, StudentActivities, StudentAttendance, StudentDirectory, ChangePassword],
        RoleKey::Lecturer => &[LecturerProfile, LecturerTeaching, ChangePassword],
        RoleKey::CourseDepartment => &[
            DeptDashboard, DeptStudents, DeptStudentActivities, DeptLecturers, DeptCourses, DeptCurricula, DeptClassCodes,
            DeptActivities, DeptTeaching, DeptGrades, DeptAdvisers, DeptFinalAssignments, DeptStaff, ChangePassword,
        ],
        RoleKey::Rectorat => &[
            RectUnits, RectStudents, RectStudentActivities, RectLecturers, RectCourses, RectCurricula, RectActivities,
            RectClassCodes, RectTeaching, RectCandidates, RectEmployees, RectFeeder, RectStaff, RectGrades, ChangePassword,
        ],
        // Single resources are added with the administrator screens; for now one entry per area
        RoleKey::Administrator => &[
            AdminDashboard, AdminInstitution, AdminPerson, AdminLocation, AdminLiterate, AdminPermissions, AdminDocument,
            AdminFeeder, AdminAgent, AdminPreference, ChangePassword,
        ],
        RoleKey::Candidate => &[CandidateDashboard, ChangePassword],
        RoleKey::Other => &[Dashboard, ChangePassword],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_has_a_home_and_change_password_without_duplicates() {
        use RoleKey::*;
        for role in [Administrator, Rectorat, CourseDepartment, Lecturer, Student, Candidate, Other] {
            let items = menu(role);
            assert_ne!(items.first(), Some(&Screen::ChangePassword), "{role:?}");
            assert_eq!(items.last(), Some(&Screen::ChangePassword), "{role:?}");
            for (i, screen) in items.iter().enumerate() {
                assert!(!items[i + 1..].contains(screen), "{role:?} repeats {screen:?}");
            }
        }
    }
}
