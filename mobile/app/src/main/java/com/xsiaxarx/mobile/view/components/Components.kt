package com.xsiaxarx.mobile.view.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AccountBalance
import androidx.compose.material.icons.outlined.AutoStories
import androidx.compose.material.icons.outlined.BarChart
import androidx.compose.material.icons.outlined.CalendarToday
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.Home
import androidx.compose.material.icons.outlined.Layers
import androidx.compose.material.icons.outlined.LightMode
import androidx.compose.material.icons.outlined.Menu
import androidx.compose.material.icons.outlined.Person
import androidx.compose.material.icons.outlined.QrCodeScanner
import androidx.compose.material.icons.outlined.School
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Storage
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.DangerRed
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalDarkTheme
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette

@Composable
fun SiakaBadge(
    label: String,
    textColor: Color,
    backgroundColor: Color,
    borderColor: Color? = null,
    dotColor: Color? = null,
    mono: Boolean = false,
    modifier: Modifier = Modifier
) {
    val shape = RoundedCornerShape(CardRadius)
    Row(
        modifier = modifier
            .clip(shape)
            .background(backgroundColor)
            .then(if (borderColor != null) Modifier.border(1.dp, borderColor, shape) else Modifier)
            .padding(horizontal = 8.dp, vertical = 3.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(5.dp)
    ) {
        if (dotColor != null) {
            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(RoundedCornerShape(2.dp))
                    .background(dotColor)
            )
        }
        Text(
            text = label,
            color = textColor,
            fontSize = 10.sp,
            fontWeight = FontWeight.SemiBold,
            fontFamily = if (mono) FontFamily.Monospace else FontFamily.Default,
            letterSpacing = if (mono) 0.4.sp else 0.sp,
            maxLines = 1
        )
    }
}

@Composable
fun KpiCard(
    label: String,
    value: String,
    caption: String? = null,
    delta: String? = null,
    deltaPositive: Boolean = true,
    modifier: Modifier = Modifier
) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(CardRadius),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Column(
            modifier = Modifier.padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(3.dp)
        ) {
            Text(
                text = label,
                fontSize = 10.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.5.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1
            )
            Text(
                text = value,
                fontSize = 22.sp,
                fontWeight = FontWeight.Bold,
                color = MaterialTheme.colorScheme.onSurface
            )
            if (caption != null || delta != null) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    if (caption != null) {
                        Text(caption, fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    if (delta != null) {
                        Text(
                            text = "${if (deltaPositive) "▲" else "▼"} $delta",
                            fontSize = 10.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = if (deltaPositive) EmeraldPrimary else DangerRed
                        )
                    }
                }
            }
        }
    }
}

/** Matches web_app/src/components/shell/Header.tsx */
@Composable
fun SiakaHeader(
    role: UserRole,
    userInitials: String,
    localeLabel: String,
    onOpenSearch: () -> Unit,
    onToggleTheme: () -> Unit,
    onToggleLocale: () -> Unit,
    onOpenRoleSwitcher: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val isDark = LocalDarkTheme.current
    val roleTokens = role.visualTokens()

    Surface(modifier = modifier.fillMaxWidth(), color = MaterialTheme.colorScheme.surface) {
        Column {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp)
                    .padding(horizontal = 16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Box(
                        modifier = Modifier
                            .size(30.dp)
                            .clip(RoundedCornerShape(CardRadius))
                            .background(EmeraldTint)
                            .border(1.dp, EmeraldBorder, RoundedCornerShape(CardRadius)),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(Icons.Outlined.School, "SIAKA", tint = palette.emeraldText, modifier = Modifier.size(17.dp))
                    }
                    Column {
                        Text("SIAKA", fontSize = 14.sp, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onSurface)
                        Text("xsia_xarx", fontSize = 9.sp, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }

                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    HeaderIconButton(Icons.Outlined.Search, "Search", onOpenSearch)
                    HeaderIconButton(
                        if (isDark) Icons.Outlined.LightMode else Icons.Outlined.DarkMode,
                        "Toggle theme",
                        onToggleTheme
                    )
                    Surface(
                        modifier = Modifier
                            .size(32.dp)
                            .clip(RoundedCornerShape(CardRadius))
                            .clickable(onClick = onToggleLocale),
                        shape = RoundedCornerShape(CardRadius),
                        color = MaterialTheme.colorScheme.surface,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(localeLabel, fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace)
                        }
                    }
                    Box(
                        modifier = Modifier
                            .size(32.dp)
                            .clip(CircleShape)
                            .background(roleTokens.solid)
                            .clickable(onClick = onOpenRoleSwitcher),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(userInitials, color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                    }
                    HeaderIconButton(Icons.Outlined.Menu, "Switch role", onOpenRoleSwitcher)
                }
            }
            HorizontalDivider(color = MaterialTheme.colorScheme.outline)
        }
    }
}

@Composable
private fun HeaderIconButton(icon: ImageVector, description: String, onClick: () -> Unit) {
    Surface(
        modifier = Modifier
            .size(32.dp)
            .clip(RoundedCornerShape(CardRadius))
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(CardRadius),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
    ) {
        Box(contentAlignment = Alignment.Center) {
            Icon(icon, description, tint = MaterialTheme.colorScheme.onSurface, modifier = Modifier.size(15.dp))
        }
    }
}

@Composable
fun RoleBottomBar(
    role: UserRole,
    tabs: List<RoleTab>,
    selectedTab: RoleTab,
    labelOf: (RoleTab) -> String,
    onSelectTab: (RoleTab) -> Unit,
    modifier: Modifier = Modifier
) {
    val tokens = role.visualTokens()
    Surface(modifier = modifier.fillMaxWidth(), color = MaterialTheme.colorScheme.surface) {
        Column {
            HorizontalDivider(color = MaterialTheme.colorScheme.outline)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 10.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                tabs.forEach { tab ->
                    val isActive = tab == selectedTab
                    val tint = if (isActive) tokens.text else MaterialTheme.colorScheme.onSurfaceVariant
                    val icon = when (tab) {
                        RoleTab.Home -> Icons.Outlined.Home
                        RoleTab.Academic -> Icons.Outlined.AutoStories
                        RoleTab.Scan -> Icons.Outlined.QrCodeScanner
                        RoleTab.Classes -> Icons.Outlined.CalendarToday
                        RoleTab.Grades, RoleTab.Trends -> Icons.Outlined.BarChart
                        RoleTab.Programs -> Icons.Outlined.AccountBalance
                        RoleTab.Modules -> Icons.Outlined.Layers
                        RoleTab.Feeder -> Icons.Outlined.Storage
                        RoleTab.Profile -> Icons.Outlined.Person
                    }
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(CardRadius))
                            .clickable { onSelectTab(tab) }
                            .padding(vertical = 2.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(3.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .width(52.dp)
                                .height(28.dp)
                                .clip(RoundedCornerShape(CardRadius))
                                .background(if (isActive) tokens.softBg else Color.Transparent)
                                .then(
                                    if (isActive) Modifier.border(1.dp, tokens.border, RoundedCornerShape(CardRadius)) else Modifier
                                ),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(icon, labelOf(tab), tint = tint, modifier = Modifier.size(18.dp))
                        }
                        Text(
                            text = labelOf(tab),
                            color = tint,
                            fontSize = 10.sp,
                            fontWeight = if (isActive) FontWeight.SemiBold else FontWeight.Medium
                        )
                    }
                }
            }
        }
    }
}

/** Command Search quick-jump dialog mirroring web_app's Ctrl+K CommandPalette. */
@Composable
fun CommandSearchDialog(
    query: String,
    onQueryChange: (String) -> Unit,
    onSelectRole: (UserRole) -> Unit,
    onDismiss: () -> Unit
) {
    val matches = UserRole.entries.filter {
        query.isBlank() ||
            it.title.contains(query, ignoreCase = true) ||
            it.code.contains(query, ignoreCase = true) ||
            it.description.contains(query, ignoreCase = true)
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = MaterialTheme.colorScheme.surface,
        title = { Text("Quick Jump", fontSize = 17.sp, fontWeight = FontWeight.Bold) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(
                    value = query,
                    onValueChange = onQueryChange,
                    placeholder = { Text("Search roles or workspaces...") },
                    singleLine = true,
                    shape = RoundedCornerShape(CardRadius),
                    modifier = Modifier.fillMaxWidth()
                )
                matches.forEach { role ->
                    val tokens = role.visualTokens()
                    Surface(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(CardRadius))
                            .clickable { onSelectRole(role) },
                        shape = RoundedCornerShape(CardRadius),
                        color = tokens.softBg,
                        border = BorderStroke(1.dp, tokens.border)
                    ) {
                        Row(
                            modifier = Modifier.padding(10.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(Modifier.weight(1f)) {
                                Text(role.title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onSurface)
                                Text(role.description, fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            SiakaBadge(role.code, tokens.text, tokens.softBg, mono = true)
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text("Close") }
        }
    )
}
