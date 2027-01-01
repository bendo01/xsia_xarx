package com.xsiaxarx.mobile.ui.model

import androidx.compose.ui.graphics.Color
import com.xsiaxarx.mobile.ui.theme.AmberBorder
import com.xsiaxarx.mobile.ui.theme.AmberSoft
import com.xsiaxarx.mobile.ui.theme.AmberWarning
import com.xsiaxarx.mobile.ui.theme.EmeraldBorder
import com.xsiaxarx.mobile.ui.theme.EmeraldDark
import com.xsiaxarx.mobile.ui.theme.EmeraldPrimary
import com.xsiaxarx.mobile.ui.theme.EmeraldTint
import com.xsiaxarx.mobile.ui.theme.IndigoBorder
import com.xsiaxarx.mobile.ui.theme.IndigoSoft
import com.xsiaxarx.mobile.ui.theme.IndigoTrend
import com.xsiaxarx.mobile.ui.theme.TealAccent
import com.xsiaxarx.mobile.ui.theme.TealBorder
import com.xsiaxarx.mobile.ui.theme.TealSoft
import com.xsiaxarx.mobile.ui.theme.VioletAdmin
import com.xsiaxarx.mobile.ui.theme.VioletBorder
import com.xsiaxarx.mobile.ui.theme.VioletSoft

enum class UserRole(
    val title: String,
    val code: String,
    val description: String,
    val initials: String,
    val accent: Color,
    val softBg: Color,
    val borderColor: Color
) {
    Student(
        title = "Student",
        code = "MHS",
        description = "Courses, GPA trend, KRS & QR check-in",
        initials = "BS",
        accent = EmeraldDark,
        softBg = EmeraldTint,
        borderColor = EmeraldBorder
    ),
    Lecturer(
        title = "Lecturer",
        code = "DSN",
        description = "Teaching load, sessions QR & grade locking",
        initials = "AF",
        accent = TealAccent,
        softBg = TealSoft,
        borderColor = TealBorder
    ),
    UnitLeader(
        title = "Unit Leader",
        code = "KPS",
        description = "Informatics Eng. · Program analytics & approvals",
        initials = "SR",
        accent = IndigoTrend,
        softBg = IndigoSoft,
        borderColor = IndigoBorder
    ),
    InstitutionLeader(
        title = "Institution Leader",
        code = "RKT",
        description = "Executive KPIs, ratios & program scorecard",
        initials = "HW",
        accent = AmberWarning,
        softBg = AmberSoft,
        borderColor = AmberBorder
    ),
    Administrator(
        title = "Administrator",
        code = "ADM",
        description = "RBAC, PDDikti Feeder sync & AI knowledge",
        initials = "AD",
        accent = VioletAdmin,
        softBg = VioletSoft,
        borderColor = VioletBorder
    )
}

data class RoleDashboardData(
    val lecturerPlannedVsRealized: List<Triple<String, Float, Float>> = listOf(
        Triple("22/23", 0.76f, 0.67f),
        Triple("23/24", 0.82f, 0.76f),
        Triple("24/25", 0.88f, 0.79f),
        Triple("25/26", 0.94f, 0.88f),
        Triple("26/27", 1.00f, 0.91f)
    ),
    val rectoratTrend: List<Triple<String, Float, Float>> = listOf(
        Triple("2022", 0.58f, 0.70f),
        Triple("2023", 0.68f, 0.75f),
        Triple("2024", 0.80f, 0.80f),
        Triple("2025", 0.90f, 0.85f),
        Triple("2026", 1.00f, 0.90f)
    )
)

val RoleSamples = RoleDashboardData()

val EmeraldAvatar = EmeraldPrimary
