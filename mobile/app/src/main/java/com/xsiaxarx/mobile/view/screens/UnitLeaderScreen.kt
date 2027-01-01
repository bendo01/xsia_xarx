package com.xsiaxarx.mobile.view.screens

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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.ApprovalStatus
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.ActionRowCard
import com.xsiaxarx.mobile.view.components.KpiCard
import com.xsiaxarx.mobile.view.components.ProgressMetricBar
import com.xsiaxarx.mobile.view.components.RoleIdentityCard
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.IndigoBorder
import com.xsiaxarx.mobile.view.theme.IndigoTrend
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SkyBorder
import com.xsiaxarx.mobile.view.theme.SkyInfo

@Composable
fun UnitLeaderScreen(
    state: AppUiState,
    onApproveRequest: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val healthColors = listOf(EmeraldPrimary, IndigoTrend, SkyInfo)

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard(
            role = UserRole.UnitLeader,
            name = state.currentUser?.name ?: "Unit Leader",
            subtitle = if (state.unitName != "-") "${state.unitName} (${state.unitCode})" else (state.activeBackendRole?.name ?: "-"),
            initials = state.currentUser?.initials ?: "UL",
            badgeLabel = state.activeBackendRole?.name?.uppercase() ?: "UNIT"
        )

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("UNIT CODE", state.unitCode, caption = state.unitName, modifier = Modifier.weight(1f))
                KpiCard("ACTIVE STATUS", if (state.unitHealth.isNotEmpty()) "LIVE" else "-", caption = state.activeBackendRole?.name ?: "Unit", modifier = Modifier.weight(1f))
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

        if (state.unitHealth.isNotEmpty()) {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Unit Health (Live)", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    state.unitHealth.forEachIndexed { idx, metric ->
                        ProgressMetricBar(metric, healthColors.getOrElse(idx) { EmeraldPrimary })
                    }
                }
            }
        } else if (!state.isLoadingData) {
            Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Text("No live unit analytics returned for this role.", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(14.dp))
            }
        }

        if (state.unitApprovals.isNotEmpty()) {
            Text("PENDING UNIT APPROVALS", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            state.unitApprovals.forEach { item ->
                val (fg, bg) = when (item.status) {
                    ApprovalStatus.APPROVED -> palette.emeraldText to EmeraldTint
                    ApprovalStatus.REVIEW -> palette.skyText to palette.skySoft
                    ApprovalStatus.PENDING -> palette.amberText to palette.amberSoft
                }
                ActionRowCard(
                    title = item.title,
                    subtitle = item.subtitle,
                    badgeLabel = item.tag,
                    badgeFg = fg,
                    badgeBg = bg,
                    onClick = { onApproveRequest(item.id) }
                )
            }
        }
    }
}

@Composable
private fun UnitOpTile(label: String, icon: ImageVector, tint: Color, bg: Color, border: Color, modifier: Modifier) {
    Surface(modifier = modifier, shape = RoundedCornerShape(CardRadius), color = bg, border = BorderStroke(1.dp, border)) {
        Column(Modifier.padding(vertical = 12.dp, horizontal = 6.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Icon(icon, label, tint = tint, modifier = Modifier.size(19.dp))
            Text(label, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface)
        }
    }
}
