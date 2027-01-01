package com.xsiaxarx.mobile.ui.screens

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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.ui.components.KpiCard
import com.xsiaxarx.mobile.ui.components.SiakaBadge
import com.xsiaxarx.mobile.ui.model.CourseRecord
import com.xsiaxarx.mobile.ui.model.SampleData
import com.xsiaxarx.mobile.ui.theme.CardRadius
import com.xsiaxarx.mobile.ui.theme.EmeraldBorder
import com.xsiaxarx.mobile.ui.theme.EmeraldDark
import com.xsiaxarx.mobile.ui.theme.EmeraldTint
import com.xsiaxarx.mobile.ui.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

/** Matches web_app/src/components/student/ActivityCourses.tsx */
@Composable
fun AcademicScreen(
    modifier: Modifier = Modifier
) {
    val student = SampleData.student
    val palette = LocalSiakaPalette.current
    val tabs = listOf("Enrolled (6)", "History", "Transcript")
    var selectedTab by remember { mutableIntStateOf(0) }

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = student.period,
                    fontSize = 19.sp,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onBackground
                )
                Text(
                    text = "Enrolled Courses (Rencana Hasil Studi)",
                    fontSize = 11.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            SiakaBadge(
                label = "UNLOCKED",
                textColor = palette.emeraldText,
                backgroundColor = EmeraldTint,
                borderColor = EmeraldBorder,
                mono = true
            )
        }

        // 4 compact stat cards matching ActivityCourses.tsx
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            KpiCard("COURSES", "6", modifier = Modifier.weight(1f))
            KpiCard("SKS", student.semesterSks.toString(), modifier = Modifier.weight(1f))
            KpiCard("IPS", student.ips, modifier = Modifier.weight(1f))
            KpiCard("IPK", student.ipk, modifier = Modifier.weight(1f))
        }

        // Segmented tabs strip matching web_app TabsList
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surfaceVariant,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Row(
                modifier = Modifier.padding(3.dp),
                horizontalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                tabs.forEachIndexed { index, title ->
                    val active = index == selectedTab
                    Surface(
                        modifier = Modifier
                            .weight(1f)
                            .clickable { selectedTab = index },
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

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            SampleData.courses.forEach { course ->
                CourseCard(course)
            }
        }
    }
}

@Composable
private fun CourseCard(course: CourseRecord) {
    val palette = LocalSiakaPalette.current
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(CardRadius),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Column(
            modifier = Modifier.padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = course.code,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Bold,
                        fontFamily = FontFamily.Monospace,
                        color = palette.emeraldText
                    )
                    Text(
                        text = "· ${course.credits} SKS",
                        fontSize = 11.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                Row(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    SiakaBadge(
                        label = course.grade,
                        textColor = course.gradeForeground,
                        backgroundColor = course.gradeBackground,
                        mono = true
                    )
                    Icon(
                        imageVector = if (course.locked) Icons.Outlined.Lock else Icons.Outlined.LockOpen,
                        contentDescription = if (course.locked) "Locked" else "Unlocked",
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(13.dp)
                    )
                }
            }
            Text(
                text = course.title,
                fontSize = 14.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurface
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = course.lecturer,
                    fontSize = 11.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Text(
                    text = "Mark ${course.mark}  •  ${course.point}",
                    fontSize = 11.sp,
                    fontWeight = FontWeight.SemiBold,
                    fontFamily = FontFamily.Monospace,
                    color = MaterialTheme.colorScheme.onSurface
                )
            }
        }
    }
}

@Preview(showBackground = true, widthDp = 412, heightDp = 915)
@Composable
private fun AcademicScreenPreview() {
    XsiaXarxTheme {
        AcademicScreen()
    }
}
