package com.xsiaxarx.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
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
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.ui.components.DualBarChart
import com.xsiaxarx.mobile.ui.components.KpiCard
import com.xsiaxarx.mobile.ui.components.RoleIdentityCard
import com.xsiaxarx.mobile.ui.components.SiakaBadge
import com.xsiaxarx.mobile.ui.model.RoleSamples
import com.xsiaxarx.mobile.ui.model.UserRole
import com.xsiaxarx.mobile.ui.theme.AmberBorder
import com.xsiaxarx.mobile.ui.theme.AmberSoft
import com.xsiaxarx.mobile.ui.theme.AmberWarning
import com.xsiaxarx.mobile.ui.theme.CardRadius
import com.xsiaxarx.mobile.ui.theme.DangerRed
import com.xsiaxarx.mobile.ui.theme.DangerSoft
import com.xsiaxarx.mobile.ui.theme.EmeraldDark
import com.xsiaxarx.mobile.ui.theme.EmeraldPrimary
import com.xsiaxarx.mobile.ui.theme.EmeraldTint
import com.xsiaxarx.mobile.ui.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

/** Matches web_app/src/components/rectorat/InstitutionDashboard.tsx */
@Composable
fun InstitutionLeaderScreen(modifier: Modifier = Modifier) {
    val palette = LocalSiakaPalette.current
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard("Prof. Hendra Wijaya", "Executive Rectorat Dashboard", UserRole.InstitutionLeader, "RECTORAT")

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("TOTAL STUDENTS", "4,820", caption = "14 programs", delta = "6.4%", modifier = Modifier.weight(1f))
                KpiCard("INSTITUTION GPA", "3.46", caption = "All faculties", delta = "0.05", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("STUDY PROGRAMS", "14", caption = "12 ideal ratio", modifier = Modifier.weight(1f))
                KpiCard("CANDIDATES", "1,140", caption = "Admissions 26", delta = "11%", modifier = Modifier.weight(1f))
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = palette.amberSoft,
            border = BorderStroke(1.dp, AmberBorder)
        ) {
            Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("EXECUTIVE INSIGHT", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = palette.amberText)
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Column {
                        Text("Top Performing Program", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text("Informatics Engineering (S1)", fontSize = 14.sp, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onSurface)
                    }
                    Text("3.58", fontSize = 22.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = EmeraldPrimary)
                }
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Enrollment vs GPA Trend", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
                            Box(Modifier.size(8.dp).clip(RoundedCornerShape(2.dp)).background(Color(0xFFF59E0B)))
                            Text("Std", fontSize = 9.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
                            Box(Modifier.size(8.dp).clip(RoundedCornerShape(2.dp)).background(EmeraldPrimary))
                            Text("GPA", fontSize = 9.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
                DualBarChart(RoleSamples.rectoratTrend, Color(0xFFF59E0B), EmeraldPrimary)
            }
        }

        Text("STUDY PROGRAM SCORECARD", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        ScorecardRow("Informatics Engineering", "642 students  •  Ratio 1:24", "3.58", palette.emeraldText, ideal = true)
        ScorecardRow("Information Systems", "580 students  •  Ratio 1:27", "3.42", palette.amberText, ideal = true)
        ScorecardRow("Civil Engineering", "410 students  •  Ratio 1:36", "2.94", palette.dangerText, ideal = false)
    }
}

@Composable
private fun ScorecardRow(name: String, meta: String, gpa: String, gpaColor: Color, ideal: Boolean) {
    val palette = LocalSiakaPalette.current
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(CardRadius),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Row(Modifier.padding(11.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(name, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                Text(meta, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(gpa, fontSize = 14.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = gpaColor)
                SiakaBadge(
                    label = if (ideal) "IDEAL" else "WATCH",
                    textColor = if (ideal) palette.emeraldText else palette.dangerText,
                    backgroundColor = if (ideal) EmeraldTint else palette.dangerSoft,
                    mono = true
                )
            }
        }
    }
}

@Preview(showBackground = true, widthDp = 412, heightDp = 915)
@Composable
private fun InstitutionLeaderPreview() {
    XsiaXarxTheme { InstitutionLeaderScreen() }
}
