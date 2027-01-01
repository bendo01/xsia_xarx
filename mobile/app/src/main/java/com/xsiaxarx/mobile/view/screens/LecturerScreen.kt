package com.xsiaxarx.mobile.view.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.QrCode2
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.TeachingClassItem
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.ActionRowCard
import com.xsiaxarx.mobile.view.components.DualBarChart
import com.xsiaxarx.mobile.view.components.KpiCard
import com.xsiaxarx.mobile.view.components.RoleIdentityCard
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SkyBorder
import com.xsiaxarx.mobile.view.theme.TealAccent
import java.util.Locale

@Composable
fun LecturerScreen(
    state: AppUiState,
    onShowQr: (TeachingClassItem) -> Unit,
    onSelectTab: (RoleTab) -> Unit,
    modifier: Modifier = Modifier
) {
    when (state.selectedTab) {
        RoleTab.Classes -> LecturerClassesTab(state = state, onShowQr = onShowQr, modifier = modifier)
        RoleTab.Scan -> LecturerQrTab(state = state, onSelectClass = onShowQr, onOpenClasses = { onSelectTab(RoleTab.Classes) }, modifier = modifier)
        else -> LecturerOverviewTab(state = state, onOpenClasses = { onSelectTab(RoleTab.Classes) }, modifier = modifier)
    }
}

@Composable
private fun LecturerOverviewTab(
    state: AppUiState,
    onOpenClasses: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val lt = state.lecturerTotals

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard(
            role = UserRole.Lecturer,
            name = lt.name.takeIf { it != "-" } ?: (state.currentUser?.name ?: "Lecturer"),
            subtitle = "Code ${lt.code}  •  ${lt.academicAdvisees} advisees",
            initials = state.currentUser?.initials ?: "LC",
            badgeLabel = "DOSEN"
        )

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("ASSIGNED CLASSES", lt.classes.toString(), caption = "${lt.coursesTaught} distinct courses", modifier = Modifier.weight(1f).clickable(onClick = onOpenClasses))
                KpiCard("TOTAL SKS LOAD", String.format(Locale.US, "%.0f", lt.credits), caption = "Cumulative", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("COMPLETION RATE", "${lt.completionRate}%", caption = "${lt.realized} / ${lt.planned} sess.", modifier = Modifier.weight(1f))
                KpiCard("ADVISEES", lt.academicAdvisees.toString(), caption = "Academic guidance", modifier = Modifier.weight(1f))
            }
        }

        if (state.lecturerTrend.isNotEmpty()) {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Planned vs Realized Sessions", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("■ Plan", fontSize = 9.sp, color = Color(0xFF94A3B8))
                            Text("■ Real", fontSize = 9.sp, color = palette.tealText)
                        }
                    }
                    DualBarChart(state.lecturerTrend, Color(0xFF94A3B8), TealAccent)
                }
            }
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text("MOST TAUGHT COURSES (LIVE)", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("All Classes →", fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = palette.tealText, modifier = Modifier.clickable(onClick = onOpenClasses))
        }
        if (state.lecturerTopCourses.isEmpty() && !state.isLoadingData) {
            Text("No teaching records returned for this lecturer.", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        } else {
            state.lecturerTopCourses.forEach { course ->
                ActionRowCard(
                    title = course.name,
                    subtitle = "Assigned teaching history",
                    badgeLabel = "${course.count}x",
                    badgeFg = palette.tealText,
                    badgeBg = palette.tealSoft
                )
            }
        }
    }
}

@Composable
private fun LecturerClassesTab(
    state: AppUiState,
    onShowQr: (TeachingClassItem) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Column {
                Text("Assigned Classes", fontSize = 19.sp, fontWeight = FontWeight.Bold)
                Text("${state.teachingClasses.size} live classes from server", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            SiakaBadge("LIVE", palette.tealText, palette.tealSoft, mono = true)
        }

        if (state.teachingClasses.isEmpty() && !state.isLoadingData) {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Text("No assigned classes returned for this lecturer.", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(14.dp))
            }
        } else {
            state.teachingClasses.forEach { cls ->
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CardRadius),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                ) {
                    Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                "${cls.code} • ${cls.section}  (${String.format(Locale.US, "%.0f", cls.credits)} SKS)",
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                                fontFamily = FontFamily.Monospace,
                                color = palette.tealText
                            )
                            SiakaBadge(cls.schedule, palette.emeraldText, EmeraldTint, mono = true)
                        }
                        Text(cls.title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                "${cls.realizedSessions}/${cls.plannedSessions} sess.  •  ${cls.room}",
                                fontSize = 11.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.weight(1f)
                            )
                            SiakaBadge(
                                label = "Show QR",
                                textColor = palette.skyText,
                                backgroundColor = palette.skySoft,
                                borderColor = SkyBorder,
                                modifier = Modifier.clickable { onShowQr(cls) }
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun LecturerQrTab(
    state: AppUiState,
    onSelectClass: (TeachingClassItem) -> Unit,
    onOpenClasses: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val selected = state.activeQrClass ?: state.teachingClasses.firstOrNull()

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Column {
                Text("Attendance QR", fontSize = 19.sp, fontWeight = FontWeight.Bold)
                Text("Display session QR for students to scan", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            SiakaBadge("DOSEN", palette.tealText, palette.tealSoft, mono = true)
        }

        if (selected == null) {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Text("No assigned class selected yet. Load your classes first.", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(14.dp))
            }
        } else {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(CardRadius),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
            ) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(18.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    SiakaBadge("${selected.code} • ${selected.schedule}", palette.tealText, palette.tealSoft, mono = true)
                    Text(selected.title, fontSize = 15.sp, fontWeight = FontWeight.Bold)
                    Box(
                        modifier = Modifier.size(210.dp).clip(RoundedCornerShape(CardRadius)).background(Color.White),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(Icons.Outlined.QrCode2, "Attendance QR", tint = Color(0xFF0F172A), modifier = Modifier.size(180.dp))
                    }
                    Text("SESSION CODE: ${selected.qrPin}", fontSize = 16.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = palette.emeraldText, letterSpacing = 2.sp)
                    Text(
                        "Teach ID: ${selected.teachId.ifBlank { "-" }}",
                        fontSize = 10.sp,
                        fontFamily = FontFamily.Monospace,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }

            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("SWITCH CLASS", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Text("All (${state.teachingClasses.size}) →", fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = palette.tealText, modifier = Modifier.clickable(onClick = onOpenClasses))
            }
            state.teachingClasses.take(5).forEach { cls ->
                val isCurrent = cls.teachId == selected.teachId
                ActionRowCard(
                    title = "${cls.code} · ${cls.title}",
                    subtitle = "${cls.schedule}  •  ${cls.realizedSessions}/${cls.plannedSessions} sess.",
                    badgeLabel = if (isCurrent) "ACTIVE" else "SELECT",
                    badgeFg = if (isCurrent) palette.emeraldText else palette.skyText,
                    badgeBg = if (isCurrent) EmeraldTint else palette.skySoft,
                    onClick = { onSelectClass(cls) }
                )
            }
        }
    }
}
