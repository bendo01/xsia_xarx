package com.xsiaxarx.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.ui.components.ApprovalRowCard
import com.xsiaxarx.mobile.ui.components.KpiCard
import com.xsiaxarx.mobile.ui.components.ProgressMetricBar
import com.xsiaxarx.mobile.ui.components.RoleIdentityCard
import com.xsiaxarx.mobile.ui.components.SiakaBadge
import com.xsiaxarx.mobile.ui.model.UserRole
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
import com.xsiaxarx.mobile.ui.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.ui.theme.SkyBorder
import com.xsiaxarx.mobile.ui.theme.SkyDark
import com.xsiaxarx.mobile.ui.theme.SkyInfo
import com.xsiaxarx.mobile.ui.theme.SkySoft
import com.xsiaxarx.mobile.ui.theme.TealAccent
import com.xsiaxarx.mobile.ui.theme.VioletAdmin
import com.xsiaxarx.mobile.ui.theme.VioletBorder
import com.xsiaxarx.mobile.ui.theme.VioletSoft
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

/** Matches web_app/src/routes/administrator/dashboard.tsx + AdminOverview.tsx */
@Composable
fun AdminScreen(modifier: Modifier = Modifier) {
    val palette = LocalSiakaPalette.current
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard("System Admin", "Platform Control & PDDikti Sync", UserRole.Administrator, "ADMIN")

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("INDIVIDUALS", "12,480", caption = "Person registry", delta = "124", modifier = Modifier.weight(1f))
                KpiCard("ACTIVE USERS", "5,104", caption = "JWT sessions", delta = "3.8%", modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                KpiCard("CLASSES", "386", caption = "Active period", modifier = Modifier.weight(1f))
                KpiCard("ROLES & RBAC", "18", caption = "142 permissions", modifier = Modifier.weight(1f))
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Column(Modifier.padding(13.dp), verticalArrangement = Arrangement.spacedBy(9.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Outlined.Sync, null, tint = palette.emeraldText, modifier = Modifier.size(15.dp))
                        Text("PDDikti Feeder Sync Parity", fontSize = 13.sp, fontWeight = FontWeight.Bold)
                    }
                    SiakaBadge("ONLINE", palette.emeraldText, EmeraldTint, dotColor = EmeraldLight, mono = true)
                }
                ProgressMetricBar("Students Registry", "99.2%", 0.992f, EmeraldPrimary)
                ProgressMetricBar("Courses & Curriculum", "100.0%", 1f, TealAccent)
                ProgressMetricBar("Semester Grades Sync", "96.4%", 0.964f, SkyInfo)
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("SYSTEM MODULES", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                AdminModuleTile("Users & Auth", "Accounts, RBAC", Icons.Outlined.Groups, palette.violetText, palette.violetSoft, VioletBorder, Modifier.weight(1f))
                AdminModuleTile("Feeder Sync", "PDDikti jobs", Icons.Outlined.Storage, palette.emeraldText, palette.emeraldSoft, EmeraldBorder, Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                AdminModuleTile("AI Chatbot", "RAG & pgvector", Icons.Outlined.SmartToy, palette.skyText, palette.skySoft, SkyBorder, Modifier.weight(1f))
                AdminModuleTile("Preferences", "SMTP, WA, App", Icons.Outlined.Tune, palette.amberText, palette.amberSoft, AmberBorder, Modifier.weight(1f))
            }
        }

        Text("RECENT SYSTEM EVENTS", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        ApprovalRowCard("Password Reset Queue", "4 pending verification requests", "4 OPEN", palette.amberText, palette.amberSoft)
        ApprovalRowCard("PGMQ Email Worker", "All 1,284 jobs delivered", "HEALTHY", palette.emeraldText, EmeraldTint)
    }
}

@Composable
private fun AdminModuleTile(title: String, subtitle: String, icon: ImageVector, tint: Color, bg: Color, border: Color, modifier: Modifier) {
    Surface(modifier = modifier, shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
        Row(modifier = Modifier.padding(11.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier
                    .size(34.dp)
                    .clip(RoundedCornerShape(CardRadius))
                    .background(bg)
                    .border(1.dp, border, RoundedCornerShape(CardRadius)),
                contentAlignment = Alignment.Center
            ) {
                Icon(icon, null, tint = tint, modifier = Modifier.size(17.dp))
            }
            Column {
                Text(title, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                Text(subtitle, fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

@Preview(showBackground = true, widthDp = 412, heightDp = 915)
@Composable
private fun AdminPreview() {
    XsiaXarxTheme { AdminScreen() }
}
