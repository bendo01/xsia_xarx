package com.xsiaxarx.mobile.model

/**
 * Pure domain models for SIAKA (xsia_xarx) mobile.
 * Follows MVC strictly: zero Android/Compose UI imports in the Model layer.
 */

enum class AppLocale(val code: String) {
    EN("EN"),
    ID("ID")
}

enum class UserRole(
    val title: String,
    val titleId: String,
    val code: String,
    val description: String,
    val initials: String,
    val badgeLabel: String
) {
    Student(
        title = "Student",
        titleId = "Mahasiswa",
        code = "MHS",
        description = "Courses, GPA trend, KRS & QR check-in",
        initials = "ST",
        badgeLabel = "STUDENT"
    ),
    Lecturer(
        title = "Lecturer",
        titleId = "Dosen",
        code = "DSN",
        description = "Teaching load, sessions QR & grade locking",
        initials = "LC",
        badgeLabel = "LECTURER"
    ),
    UnitLeader(
        title = "Unit Leader",
        titleId = "Pimpinan Unit",
        code = "KPS",
        description = "Program analytics & approvals",
        initials = "UL",
        badgeLabel = "UNIT LEADER"
    ),
    InstitutionLeader(
        title = "Institution Leader",
        titleId = "Pimpinan Institusi",
        code = "RKT",
        description = "Executive KPIs, ratios & program scorecard",
        initials = "IL",
        badgeLabel = "RECTORAT"
    ),
    Administrator(
        title = "Administrator",
        titleId = "Administrator",
        code = "ADM",
        description = "RBAC, PDDikti Feeder sync & AI knowledge",
        initials = "AD",
        badgeLabel = "ADMIN"
    );

    companion object {
        fun fromBackendName(name: String, roleableType: String? = null): UserRole {
            val n = name.lowercase().trim()
            val rt = roleableType?.lowercase() ?: ""
            return when {
                n.contains("admin") -> Administrator
                n.contains("dosen") || n.contains("lecturer") || rt.contains("lecturer") -> Lecturer
                n.contains("mahasiswa") || n.contains("student") || rt.contains("student") -> Student
                n.contains("program studi") || n.contains("kaprodi") || n.contains("sekprodi") -> UnitLeader
                n.contains("rektor") || n.contains("dekan") || n.contains("fakultas") ||
                    n.contains("pimpinan") || n.contains("yayasan") || n.contains("lpti") -> InstitutionLeader
                else -> UnitLeader
            }
        }
    }
}

data class BackendRoleItem(
    val id: String,
    val name: String,
    val mappedRole: UserRole,
    val roleableId: String? = null,
    val roleableType: String? = null,
    val institutionId: String? = null,
    val unitId: String? = null
)

data class AuthenticatedUser(
    val id: String,
    val name: String,
    val email: String,
    val individualId: String? = null,
    val currentRoleId: String? = null
) {
    val initials: String
        get() = name.trim().split(Regex("\\s+"))
            .filter { it.isNotBlank() }
            .take(2)
            .mapNotNull { it.firstOrNull()?.uppercaseChar() }
            .joinToString("")
            .ifEmpty { "U" }
}

enum class RoleTab(val key: String, val labelEn: String, val labelId: String) {
    Home("home", "Home", "Beranda"),
    Academic("academic", "Academic", "Akademik"),
    Scan("scan", "Scan QR", "Pindai QR"),
    Classes("classes", "Classes", "Kelas"),
    Grades("grades", "Grades", "Nilai"),
    Programs("programs", "Programs", "Prodi"),
    Trends("trends", "Trends", "Tren"),
    Modules("modules", "Modules", "Modul"),
    Feeder("feeder", "Feeder", "Feeder"),
    Profile("profile", "Profile", "Profil")
}

enum class GradeTone { A, B, C }
enum class AttendanceStatus { PRESENT, LATE }
enum class ApprovalStatus { PENDING, REVIEW, APPROVED }
enum class ScorecardFilter(val label: String) { ALL("All"), IDEAL("Ideal"), WATCH("Watch") }
enum class SyncStatus { ONLINE, SYNCING, SYNCED }

data class SemesterPoint(val label: String, val ips: Float, val ipk: Float)

data class SemesterHistoryRow(
    val period: String,
    val credits: Int,
    val ips: String,
    val ipk: String,
    val status: String,
    val locked: Boolean
)

data class CourseRecord(
    val code: String,
    val title: String,
    val lecturer: String,
    val credits: Int,
    val mark: String,
    val grade: String,
    val point: String,
    val tone: GradeTone,
    val locked: Boolean
)

data class AttendanceLog(
    val id: String,
    val code: String,
    val title: String,
    val timestamp: String,
    val status: AttendanceStatus
)

data class AdviserInfo(val name: String, val nidn: String, val role: String, val email: String)

data class TeachingClassItem(
    val code: String,
    val section: String,
    val title: String,
    val schedule: String,
    val room: String,
    val realizedSessions: Int,
    val plannedSessions: Int,
    val qrPin: String,
    val locked: Boolean,
    val teachId: String = "",
    val credits: Double = 0.0
)

data class UnitApprovalItem(
    val id: String,
    val title: String,
    val subtitle: String,
    val status: ApprovalStatus,
    val tag: String
)

data class ProgramScorecardItem(
    val name: String,
    val students: Int,
    val activeStudents: Int,
    val ratio: String,
    val gpa: Double,
    val lecturers: Int,
    val ideal: Boolean
)

data class SystemEventItem(
    val id: String,
    val title: String,
    val subtitle: String,
    val badge: String,
    val healthy: Boolean
)

data class StudentMetrics(
    val studentId: String = "",
    val nim: String = "-",
    val fullName: String = "-",
    val program: String = "-",
    val period: String = "-",
    val ipk: String = "0.00",
    val ips: String = "0.00",
    val totalSks: Int = 0,
    val semesterSks: Int = 0,
    val semesterCount: Int = 0,
    val adviserCount: Int = 0
)

data class LecturerTotals(
    val code: String = "-",
    val name: String = "-",
    val classes: Int = 0,
    val credits: Double = 0.0,
    val planned: Int = 0,
    val realized: Int = 0,
    val completionRate: Int = 0,
    val coursesTaught: Int = 0,
    val academicAdvisees: Int = 0
)

data class TopCourseItem(val name: String, val count: Int)

data class InstitutionTotals(
    val institutionId: String = "",
    val institutionName: String = "-",
    val totalStudents: Int = 0,
    val activeStudents: Int = 0,
    val graduatedStudents: Int = 0,
    val candidates: Int = 0,
    val programs: Int = 0,
    val idealPrograms: Int = 0,
    val lecturers: Int = 0,
    val courses: Int = 0,
    val activities: Int = 0,
    val ratio: Double = 0.0,
    val gpa: Double = 0.0,
    val topProgramName: String = "-",
    val topProgramGpa: Double = 0.0
)

data class AdminCounts(
    val individuals: Int = 0,
    val users: Int = 0,
    val roles: Int = 0,
    val permissions: Int = 0,
    val institutions: Int = 0,
    val units: Int = 0,
    val students: Int = 0,
    val lecturers: Int = 0,
    val courses: Int = 0,
    val teaches: Int = 0,
    val studentActivities: Int = 0,
    val detailActivities: Int = 0,
    val candidates: Int = 0,
    val archives: Int = 0
)

data class DualChartPoint(val label: String, val firstFraction: Float, val secondFraction: Float)

data class ProgressMetric(val label: String, val fraction: Float, val percentText: String)
