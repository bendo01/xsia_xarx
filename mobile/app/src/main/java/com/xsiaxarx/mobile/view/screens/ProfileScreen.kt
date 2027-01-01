package com.xsiaxarx.mobile.view.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import androidx.compose.material.icons.outlined.ChevronRight
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.Language
import androidx.compose.material.icons.outlined.LightMode
import androidx.compose.material.icons.outlined.Logout
import androidx.compose.material.icons.outlined.Notifications
import androidx.compose.material.icons.outlined.Send
import androidx.compose.material.icons.outlined.Storage
import androidx.compose.material.icons.outlined.SwapHoriz
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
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
import com.xsiaxarx.mobile.view.components.RoleIdentityCard
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.DangerBorder
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalDarkTheme
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SubtleForeground

@Composable
fun ProfileScreen(
    state: AppUiState,
    onSelectProfileTab: (Int) -> Unit,
    onOpenRoleSwitcher: () -> Unit,
    onToggleTheme: () -> Unit,
    onToggleLocale: () -> Unit,
    onOpenServerConfig: () -> Unit,
    onSignOut: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val isDark = LocalDarkTheme.current
    val role = state.activeRole
    val tabs = listOf("Overview", "Biodata", "Advisers")

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        RoleIdentityCard(
            role = role,
            name = state.currentUser?.name ?: role.title,
            subtitle = state.currentUser?.email ?: "-",
            initials = state.currentUser?.initials ?: role.initials,
            badgeLabel = state.activeBackendRole?.name?.uppercase() ?: role.badgeLabel
        )

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surfaceVariant,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Row(Modifier.padding(3.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                tabs.forEachIndexed { index, title ->
                    val active = index == state.profileTabIndex
                    Surface(
                        modifier = Modifier.weight(1f).clickable { onSelectProfileTab(index) },
                        shape = RoundedCornerShape(CardRadius),
                        color = if (active) MaterialTheme.colorScheme.surface else Color.Transparent,
                        border = if (active) BorderStroke(1.dp, MaterialTheme.colorScheme.outline) else null
                    ) {
                        Text(
                            title,
                            fontSize = 11.sp,
                            fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                            color = if (active) palette.emeraldText else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(vertical = 7.dp, horizontal = 8.dp)
                        )
                    }
                }
            }
        }

        when (state.profileTabIndex) {
            0 -> Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Column {
                    SectionLabel("ACCOUNT OVERVIEW")
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Active Workspace", "${role.title} (${role.code})")
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Period", state.studentMetrics.period)
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Session", "Encrypted HttpOnly Cookie")
                }
            }
            1 -> Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Column {
                    SectionLabel("PERSONAL BIODATA")
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Full Name", state.currentUser?.name ?: "-")
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Email", state.currentUser?.email ?: "-")
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Active Role", "${state.activeBackendRole?.name ?: role.title} (${role.code})")
                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                    KeyValueRow("Roles Linked", "${state.availableRoles.size} roles")
                }
            }
            else -> Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                state.advisers.forEach { adv ->
                    Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(adv.name, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                            Text("${adv.role}  •  NIDN ${adv.nidn}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            Text(adv.email, fontSize = 11.sp, color = palette.skyText, fontFamily = FontFamily.Monospace)
                        }
                    }
                }
            }
        }

        Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
            Column {
                SettingRow(Icons.Outlined.SwapHoriz, "Switch Role", "Currently ${role.title} (${role.code})", onClick = onOpenRoleSwitcher)
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                SettingRow(
                    Icons.Outlined.Storage,
                    "Server Endpoint",
                    "${state.serverConfig.environment.shortLabel} • ${state.serverConfig.hostSummary}",
                    onClick = onOpenServerConfig
                )
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                SettingRow(Icons.Outlined.Language, "Language", if (state.locale.code == "ID") "Bahasa Indonesia (ID)" else "English (EN)", onClick = onToggleLocale)
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                SettingRow(if (isDark) Icons.Outlined.LightMode else Icons.Outlined.DarkMode, "Appearance", if (isDark) "Dark mode (Active)" else "Light mode (Active)", onClick = onToggleTheme)
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                SettingRow(Icons.Outlined.Send, "Telegram Bot", "Account recovery & alerts", palette.skyText, palette.skySoft)
                HorizontalDivider(color = MaterialTheme.colorScheme.outline)
                SettingRow(Icons.Outlined.Notifications, "Notifications", "Class reminders & lock updates")
            }
        }

        OutlinedButton(
            onClick = onSignOut,
            modifier = Modifier.fillMaxWidth().height(44.dp),
            shape = RoundedCornerShape(CardRadius),
            border = BorderStroke(1.dp, DangerBorder),
            colors = ButtonDefaults.outlinedButtonColors(containerColor = palette.dangerSoft, contentColor = palette.dangerText)
        ) {
            Icon(Icons.Outlined.Logout, null, modifier = Modifier.size(16.dp))
            Spacer(Modifier.width(8.dp))
            Text("SIGN OUT", fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp)
        }
    }
}

@Composable
private fun SectionLabel(text: String) {
    Text(text, fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp))
}

@Composable
private fun KeyValueRow(label: String, value: String) {
    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 9.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(label, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.width(120.dp))
        Text(value, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
    }
}

@Composable
private fun SettingRow(
    icon: ImageVector,
    title: String,
    subtitle: String,
    iconTint: Color = LocalSiakaPalette.current.emeraldText,
    iconBackground: Color = EmeraldTint,
    onClick: () -> Unit = {}
) {
    Row(
        modifier = Modifier.fillMaxWidth().clickable(onClick = onClick).padding(horizontal = 14.dp, vertical = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(Modifier.size(32.dp).clip(RoundedCornerShape(CardRadius)).background(iconBackground), contentAlignment = Alignment.Center) {
            Icon(icon, null, tint = iconTint, modifier = Modifier.size(16.dp))
        }
        Column(Modifier.weight(1f)) {
            Text(title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            Text(subtitle, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Icon(Icons.Outlined.ChevronRight, null, tint = SubtleForeground, modifier = Modifier.size(16.dp))
    }
}
