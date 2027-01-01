package com.xsiaxarx.mobile.ui.model

import androidx.compose.ui.graphics.Color
import com.xsiaxarx.mobile.ui.theme.AmberSoft
import com.xsiaxarx.mobile.ui.theme.AmberWarning
import com.xsiaxarx.mobile.ui.theme.EmeraldDark
import com.xsiaxarx.mobile.ui.theme.EmeraldTint
import com.xsiaxarx.mobile.ui.theme.GradeABackground
import com.xsiaxarx.mobile.ui.theme.GradeAForeground
import com.xsiaxarx.mobile.ui.theme.GradeBBackground
import com.xsiaxarx.mobile.ui.theme.GradeBForeground

enum class AppTab(val label: String) {
    Home("Home"),
    Academic("Academic"),
    Scan("Scan QR"),
    Profile("Profile")
}

data class SemesterPoint(
    val label: String,
    val ips: Float,
    val ipk: Float
)

data class CourseRecord(
    val code: String,
    val title: String,
    val lecturer: String,
    val credits: Int,
    val mark: String,
    val grade: String,
    val point: String,
    val gradeBackground: Color,
    val gradeForeground: Color,
    val locked: Boolean
)

data class AttendanceLog(
    val code: String,
    val title: String,
    val timestamp: String,
    val status: String,
    val statusColor: Color,
    val statusBackground: Color
)

data class StudentProfile(
    val initials: String = "BS",
    val fullName: String = "Budi Santoso",
    val email: String = "budi.santoso@univ.ac.id",
    val nim: String = "2301010482",
    val program: String = "Informatics Engineering • S1",
    val period: String = "2026/2027 Odd",
    val ipk: String = "3.84",
    val ipkDelta: String = "0.08 (2.1%)",
    val ips: String = "3.92",
    val ipsDelta: String = "0.14 (3.7%)",
    val totalSks: Int = 112,
    val semesterSks: Int = 20,
    val roleLabel: String = "Student (MHS)",
    val adviser: String = "Dr. Ahmad Fauzi, M.Kom"
)

object SampleData {
    val student = StudentProfile()

    val trend = listOf(
        SemesterPoint("S1", 3.50f, 3.50f),
        SemesterPoint("S2", 3.70f, 3.60f),
        SemesterPoint("S3", 3.80f, 3.67f),
        SemesterPoint("S4", 3.75f, 3.72f),
        SemesterPoint("S5", 3.92f, 3.84f)
    )

    val courses = listOf(
        CourseRecord("INF-301", "Distributed Systems", "Dr. Ahmad Fauzi, M.Kom", 3, "89.5", "A", "4.00", GradeABackground, GradeAForeground, locked = true),
        CourseRecord("INF-314", "Database Architecture", "Siti Rahmawati, M.T", 3, "86.0", "A", "4.00", GradeABackground, GradeAForeground, locked = true),
        CourseRecord("MAT-205", "Applied Statistics", "Prof. Hendra Wijaya", 3, "81.2", "B+", "3.50", GradeBBackground, GradeBForeground, locked = false),
        CourseRecord("INF-322", "Mobile Computing", "Dian Prasetyo, M.Cs", 3, "91.0", "A", "4.00", GradeABackground, GradeAForeground, locked = false),
        CourseRecord("INF-330", "Software Engineering", "Rina Kusuma, M.Kom", 4, "88.4", "A", "4.00", GradeABackground, GradeAForeground, locked = true)
    )

    val recentAttendance = listOf(
        AttendanceLog("INF-314", "Database Architecture", "Yesterday • 10:04", "PRESENT", EmeraldDark, EmeraldTint),
        AttendanceLog("MAT-205", "Applied Statistics", "Mon • 13:32", "PRESENT", EmeraldDark, EmeraldTint),
        AttendanceLog("INF-322", "Mobile Computing", "Fri • 15:40", "LATE", AmberWarning, AmberSoft)
    )
}
