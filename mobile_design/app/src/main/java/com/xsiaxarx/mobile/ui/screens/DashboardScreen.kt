package com.xsiaxarx.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AutoStories
import androidx.compose.material.icons.outlined.Badge
import androidx.compose.material.icons.outlined.Groups
import androidx.compose.material.icons.outlined.QrCodeScanner
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.ui.components.KpiCard
import com.xsiaxarx.mobile.ui.components.SiakaBadge
import com.xsiaxarx.mobile.ui.model.SampleData
import com.xsiaxarx.mobile.ui.theme.AmberBorder
import com.xsiaxarx.mobile.ui.theme.AmberSoft
import com.xsiaxarx.mobile.ui.theme.AmberWarning
import com.xsiaxarx.mobile.ui.theme.CardRadius
import com.xsiaxarx.mobile.ui.theme.EmeraldBorder
import com.xsiaxarx.mobile.ui.theme.EmeraldDark
import com.xsiaxarx.mobile.ui.theme.EmeraldLight
import com.xsiaxarx.mobile.ui.theme.EmeraldPrimary
import com.xsiaxarx.mobile.ui.theme.EmeraldSoft
import com.xsiaxarx.mobile.ui.theme.EmeraldTint
import com.xsiaxarx.mobile.ui.theme.IndigoTrend
import com.xsiaxarx.mobile.ui.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.ui.theme.SkyBorder
import com.xsiaxarx.mobile.ui.theme.SkyDark
import com.xsiaxarx.mobile.ui.theme.SkyInfo
import com.xsiaxarx.mobile.ui.theme.SkySoft
import com.xsiaxarx.mobile.ui.theme.TealAccent
import com.xsiaxarx.mobile.ui.theme.TealBorder
import com.xsiaxarx.mobile.ui.theme.TealSoft
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

/** Matches web_app/src/components/student/StudentProfileView.tsx Overview tab */
@Composable
fun DashboardScreen(
    onOpenAcademic: () -> Unit,
    onOpenScan: () -> Unit,
    onOpenProfile: () -> Unit,
    modifier: Modifier = Modifier
) {
    val student = SampleData.student
    val palette = LocalSiakaPalette.current

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        // Identity card
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Row(
                modifier = Modifier.padding(14.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    modifier = Modifier.weight(1f),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Box(
                        modifier = Modifier
                            .size(48.dp)
                            .clip(CircleShape)
                            .background(EmeraldPrimary),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = student.initials,
                            color = Color.White,
                            fontSize = 16.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                    Column {
                        Text(
                            text = student.fullName,
                            fontSize = 17.sp,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSurface
                        )
                        Text(
                            text = "NIM ${student.nim} · Informatics Eng.",
                            fontSize = 11.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
                SiakaBadge(
                    label = "Active",
                    textColor = palette.emeraldText,
                    backgroundColor = EmeraldTint,
                    borderColor = EmeraldBorder,
                    dotColor = EmeraldLight
                )
            }
        }

        // 2x2 KPI grid matching web_app Kpi.tsx
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                KpiCard(
                    label = "CUMULATIVE IPK",
                    value = student.ipk,
                    caption = "Sem 5",
                    delta = student.ipkDelta,
                    modifier = Modifier.weight(1f)
                )
                KpiCard(
                    label = "SEMESTER IPS",
                    value = student.ips,
                    delta = student.ipsDelta,
                    modifier = Modifier.weight(1f)
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                KpiCard(
                    label = "CUMULATIVE SKS",
                    value = student.totalSks.toString(),
                    caption = "+${student.semesterSks} SKS",
                    modifier = Modifier.weight(1f)
                )
                KpiCard(
                    label = "BEST SEMESTER",
                    value = student.ips,
                    caption = student.period,
                    modifier = Modifier.weight(1f)
                )
            }
        }

        // Academic Performance Trend (Sky IPS bars + Indigo IPK bars)
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = "Academic Performance Trend",
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        LegendDot(color = SkyInfo, label = "IPS")
                        LegendDot(color = IndigoTrend, label = "IPK")
                    }
                }
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CardRadius),
                    color = MaterialTheme.colorScheme.background,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 12.dp, vertical = 12.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.Bottom
                    ) {
                        SampleData.trend.forEach { point ->
                            Column(
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Row(
                                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                                    verticalAlignment = Alignment.Bottom
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .width(16.dp)
                                            .height((point.ips * 22).dp)
                                            .clip(RoundedCornerShape(topStart = 2.dp, topEnd = 2.dp))
                                            .background(SkyInfo)
                                    )
                                    Box(
                                        modifier = Modifier
                                            .width(16.dp)
                                            .height((point.ipk * 22).dp)
                                            .clip(RoundedCornerShape(topStart = 2.dp, topEnd = 2.dp))
                                            .background(IndigoTrend)
                                    )
                                }
                                Text(
                                    text = point.label,
                                    fontSize = 10.sp,
                                    fontFamily = FontFamily.Monospace,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                }
            }
        }

        // Quick access tiles
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                text = "QUICK ACCESS",
                fontSize = 10.sp,
                fontWeight = FontWeight.Bold,
                fontFamily = FontFamily.Monospace,
                letterSpacing = 0.8.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                QuickTile("Grades", Icons.Outlined.AutoStories, palette.emeraldText, palette.emeraldSoft, EmeraldBorder, onOpenAcademic, Modifier.weight(1f))
                QuickTile("Scan QR", Icons.Outlined.QrCodeScanner, palette.skyText, palette.skySoft, SkyBorder, onOpenScan, Modifier.weight(1f))
                QuickTile("Advisers", Icons.Outlined.Groups, palette.tealText, palette.tealSoft, TealBorder, onOpenProfile, Modifier.weight(1f))
                QuickTile("Biodata", Icons.Outlined.Badge, palette.amberText, palette.amberSoft, AmberBorder, onOpenProfile, Modifier.weight(1f))
            }
        }

        // Recent semester summary
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .clickable(onClick = onOpenAcademic),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = "Recent Academic Semester",
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Text(
                        text = "Detail →",
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = palette.emeraldText
                    )
                }
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            text = student.period,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onSurface
                        )
                        Text(
                            text = "${student.semesterSks} SKS  •  IPS ${student.ips}  •  IPK ${student.ipk}",
                            fontSize = 11.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        SiakaBadge("Active", palette.emeraldText, EmeraldTint)
                        SiakaBadge("Open", palette.skyText, palette.skySoft)
                    }
                }
            }
        }
    }
}

@Composable
private fun LegendDot(color: Color, label: String) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(8.dp)
                .clip(RoundedCornerShape(2.dp))
                .background(color)
        )
        Text(
            text = label,
            fontSize = 10.sp,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

@Composable
private fun QuickTile(
    label: String,
    icon: ImageVector,
    tint: Color,
    background: Color,
    border: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Surface(
        modifier = modifier
            .clip(RoundedCornerShape(CardRadius))
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(CardRadius),
        color = background,
        border = BorderStroke(1.dp, border)
    ) {
        Column(
            modifier = Modifier.padding(vertical = 12.dp, horizontal = 6.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Icon(
                imageVector = icon,
                contentDescription = label,
                tint = tint,
                modifier = Modifier.size(19.dp)
            )
            Text(
                text = label,
                fontSize = 11.sp,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurface
            )
        }
    }
}

@Preview(showBackground = true, widthDp = 412, heightDp = 915)
@Composable
private fun DashboardScreenPreview() {
    XsiaXarxTheme {
        DashboardScreen(onOpenAcademic = {}, onOpenScan = {}, onOpenProfile = {})
    }
}
