package com.xsiaxarx.mobile.view.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.material.icons.outlined.Groups
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material.icons.outlined.Storage
import androidx.compose.material.icons.outlined.Sync
import androidx.compose.material.icons.outlined.Tune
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
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.ActionRowCard
import com.xsiaxarx.mobile.view.components.KpiCard
import com.xsiaxarx.mobile.view.components.ProgressMetricBar
import com.xsiaxarx.mobile.view.components.RoleIdentityCard
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldLight
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SkyBorder
import com.xsiaxarx.mobile.view.theme.SkyInfo
import com.xsiaxarx.mobile.view.theme.TealAccent
import com.xsiaxarx.mobile.view.theme.VioletBorder
import java.text.NumberFormat
import java.util.Locale

private fun fmt(n: Int): String = NumberFormat.getIntegerInstance(Locale.US).format(n)

@Composable
fun AdminScreen(
    state: AppUiState,
    onRunSync: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val c = state.adminCounts
    val parityColors = listOf(EmeraldPrimary, TealAccent, SkyInfo)

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard(
            role = UserRole.Administrator,
            name = state.currentUser?.name ?: "Administrator",
            subtitle = state.serverConfig.hostSummary,
            initials = state.currentUser?.initials ?: "AD",
            badgeLabel = "ADMIN"
        )

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("INDIVIDUALS", fmt(c.individuals), caption = "${fmt(c.students)} students", modifier = Modifier.weight(1f))
                KpiCard("ACTIVE USERS", fmt(c.users), caption = "${fmt(c.lecturers)} lecturers", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("CLASSES", fmt(c.teaches), caption = "${fmt(c.courses)} courses", modifier = Modifier.weight(1f))
                KpiCard("ROLES & RBAC", fmt(c.roles), caption = "${fmt(c.permissions)} permissions", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("INSTITUTIONS", fmt(c.institutions), caption = "${fmt(c.units)} units", modifier = Modifier.weight(1f))
                KpiCard("DETAIL ROWS", fmt(c.detailActivities), caption = "${fmt(c.studentActivities)} activities", modifier = Modifier.weight(1f))
            }
        }

        Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
            Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(9.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Outlined.Sync, null, tint = palette.emeraldText, modifier = Modifier.size(15.dp))
                        Text("Live Platform Coverage", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    }
                    SiakaBadge(
                        label = state.syncStatus.name,
                        textColor = palette.emeraldText,
                        backgroundColor = EmeraldTint,
                        dotColor = EmeraldLight,
                        mono = true,
                        modifier = Modifier.clickable(onClick = onRunSync)
                    )
                }
                state.feederParity.forEachIndexed { idx, metric ->
                    ProgressMetricBar(metric, parityColors.getOrElse(idx) { EmeraldPrimary })
                }
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("SYSTEM MODULES", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                AdminModuleTile("Users & Auth", "${fmt(c.users)} accounts", Icons.Outlined.Groups, palette.violetText, palette.violetSoft, VioletBorder, Modifier.weight(1f))
                AdminModuleTile("Refresh Live", "Reload server", Icons.Outlined.Storage, palette.emeraldText, palette.emeraldSoft, EmeraldBorder, Modifier.weight(1f), onClick = onRunSync)
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                AdminModuleTile("Archives", "${fmt(c.archives)} files", Icons.Outlined.SmartToy, palette.skyText, palette.skySoft, SkyBorder, Modifier.weight(1f))
                AdminModuleTile("Candidates", "${fmt(c.candidates)} PMB", Icons.Outlined.Tune, palette.amberText, palette.amberSoft, AmberBorder, Modifier.weight(1f))
            }
        }

        if (state.systemEvents.isNotEmpty()) {
            Text("LIVE SYSTEM SNAPSHOT", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            state.systemEvents.forEach { ev ->
                ActionRowCard(ev.title, ev.subtitle, ev.badge, palette.emeraldText, EmeraldTint)
            }
        }
    }
}

@Composable
private fun AdminModuleTile(
    title: String,
    subtitle: String,
    icon: ImageVector,
    tint: Color,
    bg: Color,
    border: Color,
    modifier: Modifier,
    onClick: (() -> Unit)? = null
) {
    Surface(
        modifier = modifier.then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier),
        shape = RoundedCornerShape(CardRadius),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Row(Modifier.padding(11.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(34.dp).clip(RoundedCornerShape(CardRadius)).background(bg).border(1.dp, border, RoundedCornerShape(CardRadius)), contentAlignment = Alignment.Center) {
                Icon(icon, null, tint = tint, modifier = Modifier.size(17.dp))
            }
            Column {
                Text(title, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                Text(subtitle, fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}
