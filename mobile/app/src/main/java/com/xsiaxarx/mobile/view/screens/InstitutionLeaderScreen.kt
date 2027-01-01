package com.xsiaxarx.mobile.view.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.ProgramScorecardItem
import com.xsiaxarx.mobile.model.ScorecardFilter
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.DualBarChart
import com.xsiaxarx.mobile.view.components.KpiCard
import com.xsiaxarx.mobile.view.components.RoleIdentityCard
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.AmberBar
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import java.text.NumberFormat
import java.util.Locale

private fun fmtInt(n: Int): String = NumberFormat.getIntegerInstance(Locale.US).format(n)

@Composable
fun InstitutionLeaderScreen(
    state: AppUiState,
    filteredScorecards: List<ProgramScorecardItem>,
    onSelectFilter: (ScorecardFilter) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val t = state.institutionTotals

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard(
            role = UserRole.InstitutionLeader,
            name = state.currentUser?.name ?: "-",
            subtitle = t.institutionName,
            initials = state.currentUser?.initials ?: "IL",
            badgeLabel = state.activeBackendRole?.name?.uppercase() ?: "RECTORAT"
        )

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("TOTAL STUDENTS", fmtInt(t.totalStudents), caption = "${fmtInt(t.activeStudents)} active", modifier = Modifier.weight(1f))
                KpiCard("INSTITUTION GPA", String.format(Locale.US, "%.2f", t.gpa), caption = "${fmtInt(t.graduatedStudents)} graduated", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("STUDY PROGRAMS", fmtInt(t.programs), caption = "${t.idealPrograms} ideal ratio", modifier = Modifier.weight(1f))
                KpiCard("CANDIDATES", fmtInt(t.candidates), caption = "${fmtInt(t.lecturers)} lecturers", modifier = Modifier.weight(1f))
            }
        }

        if (t.topProgramName != "-") {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = palette.amberSoft, border = BorderStroke(1.dp, AmberBorder)) {
                Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("TOP PERFORMING PROGRAM (LIVE)", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = palette.amberText)
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(t.topProgramName, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                            Text("Overall Ratio 1:${String.format(Locale.US, "%.1f", t.ratio)}  •  ${fmtInt(t.courses)} courses", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Text(String.format(Locale.US, "%.2f", t.topProgramGpa), fontSize = 22.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = palette.emeraldText)
                    }
                }
            }
        }

        if (state.rectoratTrend.isNotEmpty()) {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Enrollment vs GPA Trend", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("■ Std", fontSize = 9.sp, color = AmberBar)
                            Text("■ GPA", fontSize = 9.sp, color = palette.emeraldText)
                        }
                    }
                    DualBarChart(state.rectoratTrend, AmberBar, EmeraldPrimary)
                }
            }
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text("PROGRAM SCORECARD", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                ScorecardFilter.entries.forEach { f ->
                    val active = f == state.scorecardFilter
                    SiakaBadge(
                        label = f.label,
                        textColor = if (active) palette.amberText else MaterialTheme.colorScheme.onSurfaceVariant,
                        backgroundColor = if (active) palette.amberSoft else MaterialTheme.colorScheme.surfaceVariant,
                        borderColor = if (active) AmberBorder else null,
                        mono = true,
                        modifier = Modifier.clickable { onSelectFilter(f) }
                    )
                }
            }
        }

        if (filteredScorecards.isEmpty() && !state.isLoadingData) {
            Text("No study programs match this filter.", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        } else {
            filteredScorecards.forEach { sc ->
                val gpaColor = when {
                    sc.gpa >= 3.5 -> palette.emeraldText
                    sc.gpa >= 3.0 -> palette.amberText
                    else -> palette.dangerText
                }
                Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                    Row(Modifier.padding(11.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(sc.name, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                            Text("${fmtInt(sc.students)} students (${fmtInt(sc.activeStudents)} active)  •  Ratio ${sc.ratio}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            Text(String.format(Locale.US, "%.2f", sc.gpa), fontSize = 14.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = gpaColor)
                            SiakaBadge(
                                if (sc.ideal) "IDEAL" else "WATCH",
                                if (sc.ideal) palette.emeraldText else palette.dangerText,
                                if (sc.ideal) EmeraldTint else palette.dangerSoft,
                                mono = true
                            )
                        }
                    }
                }
            }
        }
    }
}
