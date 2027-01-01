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
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.LockOpen
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.CourseRecord
import com.xsiaxarx.mobile.model.GradeTone
import com.xsiaxarx.mobile.view.components.KpiCard
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette

@Composable
fun StudentAcademicScreen(
    state: AppUiState,
    onSelectTab: (Int) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val tabs = listOf("Enrolled (${state.courses.size})", "History", "Transcript")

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
                Text(state.studentMetrics.period, fontSize = 19.sp, fontWeight = FontWeight.Bold)
                Text("Enrolled Courses (Rencana Hasil Studi)", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            SiakaBadge("UNLOCKED", palette.emeraldText, EmeraldTint, EmeraldBorder, mono = true)
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            KpiCard("COURSES", state.courses.size.toString(), modifier = Modifier.weight(1f))
            KpiCard("SKS", state.studentMetrics.semesterSks.toString(), modifier = Modifier.weight(1f))
            KpiCard("IPS", state.studentMetrics.ips, modifier = Modifier.weight(1f))
            KpiCard("IPK", state.studentMetrics.ipk, modifier = Modifier.weight(1f))
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surfaceVariant,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Row(Modifier.padding(3.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                tabs.forEachIndexed { index, title ->
                    val active = index == state.academicTabIndex
                    Surface(
                        modifier = Modifier.weight(1f).clickable { onSelectTab(index) },
                        shape = RoundedCornerShape(CardRadius),
                        color = if (active) MaterialTheme.colorScheme.surface else Color.Transparent,
                        border = if (active) BorderStroke(1.dp, MaterialTheme.colorScheme.outline) else null
                    ) {
                        Text(
                            text = title,
                            fontSize = 11.sp,
                            fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                            color = if (active) palette.emeraldText else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(vertical = 7.dp, horizontal = 8.dp)
                        )
                    }
                }
            }
        }

        when (state.academicTabIndex) {
            0 -> state.courses.forEach { CourseCard(it) }
            1 -> state.semesterHistory.forEach { row ->
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CardRadius),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                ) {
                    Row(Modifier.padding(12.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(row.period, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                            Text("${row.credits} SKS  •  IPS ${row.ips}  •  IPK ${row.ipk}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        SiakaBadge(row.status.uppercase(), if (row.locked) palette.skyText else palette.emeraldText, if (row.locked) palette.skySoft else EmeraldTint, mono = true)
                    }
                }
            }
            else -> {
                val totalPoints = state.courses.sumOf { it.credits * it.point.toDouble() }
                val totalCredits = state.courses.sumOf { it.credits }
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CardRadius),
                    color = palette.emeraldSoft,
                    border = BorderStroke(1.dp, EmeraldBorder)
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("TRANSCRIPT SUMMARY", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = palette.emeraldText)
                        Text("Cumulative Credits: ${state.studentMetrics.totalSks} SKS  •  IPK ${state.studentMetrics.ipk}", fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        Text("Current Semester Quality Points: ${"%.1f".format(totalPoints)} / ${totalCredits * 4}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
                state.courses.forEach { CourseCard(it) }
            }
        }
    }
}

@Composable
private fun CourseCard(course: CourseRecord) {
    val palette = LocalSiakaPalette.current
    val (bg, fg) = when (course.tone) {
        GradeTone.A -> palette.gradeABg to palette.gradeAFg
        GradeTone.B -> palette.gradeBBg to palette.gradeBFg
        GradeTone.C -> palette.amberSoft to palette.amberText
    }
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(CardRadius),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(course.code, fontSize = 11.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = palette.emeraldText)
                    Text("· ${course.credits} SKS", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    SiakaBadge(course.grade, fg, bg, mono = true)
                    Icon(if (course.locked) Icons.Outlined.Lock else Icons.Outlined.LockOpen, null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(13.dp))
                }
            }
            Text(course.title, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(course.lecturer, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Text("Mark ${course.mark}  •  ${course.point}", fontSize = 11.sp, fontWeight = FontWeight.SemiBold, fontFamily = FontFamily.Monospace)
            }
        }
    }
}
