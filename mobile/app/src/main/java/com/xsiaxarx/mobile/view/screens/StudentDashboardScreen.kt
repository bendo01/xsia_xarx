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
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.KpiCard
import com.xsiaxarx.mobile.view.components.RoleIdentityCard
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.IndigoTrend
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SkyBorder
import com.xsiaxarx.mobile.view.theme.SkyInfo
import com.xsiaxarx.mobile.view.theme.TealBorder

@Composable
fun StudentDashboardScreen(
    state: AppUiState,
    onNavigateTab: (RoleTab) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val m = state.studentMetrics

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        RoleIdentityCard(
            role = UserRole.Student,
            name = m.fullName.takeIf { it != "-" } ?: (state.currentUser?.name ?: "Student"),
            subtitle = "NIM ${m.nim} · ${m.program}",
            initials = state.currentUser?.initials ?: "ST",
            badgeLabel = "MAHASISWA"
        )

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("CUMULATIVE IPK", m.ipk, caption = "${m.semesterCount} semesters", modifier = Modifier.weight(1f))
                KpiCard("SEMESTER IPS", m.ips, caption = m.period, modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("CUMULATIVE SKS", m.totalSks.toString(), caption = "+${m.semesterSks} SKS", modifier = Modifier.weight(1f))
                KpiCard("ADVISERS", m.adviserCount.toString(), caption = "Academic guidance", modifier = Modifier.weight(1f))
            }
        }

        if (state.studentTrend.isNotEmpty()) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(CardRadius),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
            ) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Academic Performance Trend", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            LegendSwatch(SkyInfo, "IPS")
                            LegendSwatch(IndigoTrend, "IPK")
                        }
                    }
                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(CardRadius),
                        color = MaterialTheme.colorScheme.background,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.Bottom
                        ) {
                            state.studentTrend.forEach { point ->
                                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.Bottom) {
                                        Box(Modifier.width(16.dp).height((point.ips * 22).dp).clip(RoundedCornerShape(topStart = 2.dp, topEnd = 2.dp)).background(SkyInfo))
                                        Box(Modifier.width(16.dp).height((point.ipk * 22).dp).clip(RoundedCornerShape(topStart = 2.dp, topEnd = 2.dp)).background(IndigoTrend))
                                    }
                                    Text(point.label, fontSize = 10.sp, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                }
            }
        } else if (!state.isLoadingData) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(CardRadius),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
            ) {
                Text(
                    "No semester activity records found on server for NIM ${m.nim} (${m.program}).",
                    fontSize = 12.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(14.dp)
                )
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("QUICK ACCESS", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                DashTile("Grades", Icons.Outlined.AutoStories, palette.emeraldText, palette.emeraldSoft, EmeraldBorder, { onNavigateTab(RoleTab.Academic) }, Modifier.weight(1f))
                DashTile("Scan QR", Icons.Outlined.QrCodeScanner, palette.skyText, palette.skySoft, SkyBorder, { onNavigateTab(RoleTab.Scan) }, Modifier.weight(1f))
                DashTile("Advisers", Icons.Outlined.Groups, palette.tealText, palette.tealSoft, TealBorder, { onNavigateTab(RoleTab.Profile) }, Modifier.weight(1f))
                DashTile("Biodata", Icons.Outlined.Badge, palette.amberText, palette.amberSoft, AmberBorder, { onNavigateTab(RoleTab.Profile) }, Modifier.weight(1f))
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth().clickable { onNavigateTab(RoleTab.Academic) },
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Recent Academic Semester", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    Text("Detail →", fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = palette.emeraldText)
                }
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Column {
                        Text(m.period, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        Text("${m.semesterSks} SKS  •  IPS ${m.ips}  •  IPK ${m.ipk}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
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
private fun LegendSwatch(color: Color, label: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(8.dp).clip(RoundedCornerShape(2.dp)).background(color))
        Text(label, fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun DashTile(label: String, icon: ImageVector, tint: Color, bg: Color, border: Color, onClick: () -> Unit, modifier: Modifier) {
    Surface(
        modifier = modifier.clip(RoundedCornerShape(CardRadius)).clickable(onClick = onClick),
        shape = RoundedCornerShape(CardRadius),
        color = bg,
        border = BorderStroke(1.dp, border)
    ) {
        Column(Modifier.padding(vertical = 12.dp, horizontal = 6.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Icon(icon, label, tint = tint, modifier = Modifier.size(19.dp))
            Text(label, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface)
        }
    }
}
