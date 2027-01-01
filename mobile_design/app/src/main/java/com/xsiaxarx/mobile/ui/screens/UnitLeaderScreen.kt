package com.xsiaxarx.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.material.icons.outlined.AutoStories
import androidx.compose.material.icons.outlined.BarChart
import androidx.compose.material.icons.outlined.CalendarToday
import androidx.compose.material.icons.outlined.WorkspacePremium
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.ui.components.ApprovalRowCard
import com.xsiaxarx.mobile.ui.components.KpiCard
import com.xsiaxarx.mobile.ui.components.ProgressMetricBar
import com.xsiaxarx.mobile.ui.components.RoleIdentityCard
import com.xsiaxarx.mobile.ui.model.UserRole
import com.xsiaxarx.mobile.ui.theme.AmberBorder
import com.xsiaxarx.mobile.ui.theme.AmberSoft
import com.xsiaxarx.mobile.ui.theme.AmberWarning
import com.xsiaxarx.mobile.ui.theme.CardRadius
import com.xsiaxarx.mobile.ui.theme.EmeraldBorder
import com.xsiaxarx.mobile.ui.theme.EmeraldDark
import com.xsiaxarx.mobile.ui.theme.EmeraldPrimary
import com.xsiaxarx.mobile.ui.theme.EmeraldSoft
import com.xsiaxarx.mobile.ui.theme.IndigoBorder
import com.xsiaxarx.mobile.ui.theme.IndigoSoft
import com.xsiaxarx.mobile.ui.theme.IndigoTrend
import com.xsiaxarx.mobile.ui.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.ui.theme.SkyBorder
import com.xsiaxarx.mobile.ui.theme.SkyDark
import com.xsiaxarx.mobile.ui.theme.SkyInfo
import com.xsiaxarx.mobile.ui.theme.SkySoft
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

/** Matches web_app/src/components/unit/UnitAnalytics.tsx + course-department routes */
@Composable
fun UnitLeaderScreen(modifier: Modifier = Modifier) {
    val palette = LocalSiakaPalette.current
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard("Siti Rahmawati", "Informatics Engineering · S1", UserRole.UnitLeader, "UNIT LEADER")

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("ACTIVE STUDENTS", "642", caption = "Sem 26/27 Odd", delta = "4.2%", modifier = Modifier.weight(1f))
                KpiCard("PROGRAM AVG GPA", "3.58", caption = "Cum Laude 28%", delta = "0.06", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("LECTURERS", "27", caption = "24 active", modifier = Modifier.weight(1f))
                KpiCard("RATIO (L:S)", "1 : 24", caption = "Ideal standard", modifier = Modifier.weight(1f))
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("UNIT OPERATIONS", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                UnitOpTile("Classes", Icons.Outlined.CalendarToday, palette.indigoText, palette.indigoSoft, IndigoBorder, Modifier.weight(1f))
                UnitOpTile("Courses", Icons.Outlined.AutoStories, palette.emeraldText, palette.emeraldSoft, EmeraldBorder, Modifier.weight(1f))
                UnitOpTile("Grades", Icons.Outlined.BarChart, palette.skyText, palette.skySoft, SkyBorder, Modifier.weight(1f))
                UnitOpTile("Thesis", Icons.Outlined.WorkspacePremium, palette.amberText, palette.amberSoft, AmberBorder, Modifier.weight(1f))
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Study Program Health", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                ProgressMetricBar("KRS Approval Progress", "94%", 0.94f, EmeraldPrimary)
                ProgressMetricBar("Grade Submission & Lock", "78%", 0.78f, IndigoTrend)
                ProgressMetricBar("Final Assignment Active", "62%", 0.62f, SkyInfo)
            }
        }

        Text("PENDING UNIT APPROVALS", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        ApprovalRowCard("Teach Decree Batch #14", "12 classes awaiting sign-off", "PENDING", palette.amberText, palette.amberSoft)
        ApprovalRowCard("Class Code Schedule Change", "INF-314 Lab C -> Lab A", "REVIEW", palette.skyText, palette.skySoft)
        ApprovalRowCard("Student KRS Override", "3 students > 22 SKS", "3 REQ", palette.indigoText, palette.indigoSoft)
    }
}

@Composable
private fun UnitOpTile(label: String, icon: ImageVector, tint: Color, bg: Color, border: Color, modifier: Modifier) {
    Surface(modifier = modifier, shape = RoundedCornerShape(CardRadius), color = bg, border = BorderStroke(1.dp, border)) {
        Column(
            modifier = Modifier.padding(vertical = 12.dp, horizontal = 6.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Icon(icon, label, tint = tint, modifier = Modifier.size(19.dp))
            Text(label, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface)
        }
    }
}

@Preview(showBackground = true, widthDp = 412, heightDp = 915)
@Composable
private fun UnitLeaderPreview() {
    XsiaXarxTheme { UnitLeaderScreen() }
}
