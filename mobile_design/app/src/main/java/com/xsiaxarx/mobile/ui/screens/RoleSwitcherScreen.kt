package com.xsiaxarx.mobile.ui.screens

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
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AccountBalance
import androidx.compose.material.icons.outlined.AutoStories
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Layers
import androidx.compose.material.icons.outlined.School
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.ui.components.SiakaBadge
import com.xsiaxarx.mobile.ui.model.UserRole
import com.xsiaxarx.mobile.ui.theme.BorderStrongLight
import com.xsiaxarx.mobile.ui.theme.CardRadius
import com.xsiaxarx.mobile.ui.theme.EmeraldPrimary
import com.xsiaxarx.mobile.ui.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.ui.theme.SkyBorder
import com.xsiaxarx.mobile.ui.theme.SkyDark
import com.xsiaxarx.mobile.ui.theme.SkySoft
import com.xsiaxarx.mobile.ui.theme.TealAccent
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

/** Matches web_app Header.tsx multi-role switcher dropdown. */
@Composable
fun RoleSwitcherScreen(
    currentRole: UserRole,
    onSelectRole: (UserRole) -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier
) {
    var pendingRole by remember(currentRole) { mutableStateOf(currentRole) }

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    text = "Switch Active Role",
                    fontSize = 20.sp,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onBackground
                )
                Text(
                    text = "${UserRole.entries.size} ROLES AVAILABLE FOR THIS ACCOUNT",
                    fontSize = 10.sp,
                    fontWeight = FontWeight.SemiBold,
                    fontFamily = FontFamily.Monospace,
                    letterSpacing = 0.6.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            Surface(
                modifier = Modifier
                    .size(32.dp)
                    .clip(RoundedCornerShape(CardRadius))
                    .clickable(onClick = onDismiss),
                shape = RoundedCornerShape(CardRadius),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(Icons.Outlined.Close, "Close", tint = MaterialTheme.colorScheme.onSurface, modifier = Modifier.size(16.dp))
                }
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = MaterialTheme.colorScheme.surfaceVariant,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
        ) {
            Row(
                modifier = Modifier.padding(12.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(EmeraldPrimary),
                    contentAlignment = Alignment.Center
                ) {
                    Text("AF", color = Color.White, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                }
                Column {
                    Text("Dr. Ahmad Fauzi, M.Kom", fontSize = 13.sp, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onSurface)
                    Text("Universitas Contoh  •  091017", fontSize = 11.sp, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            UserRole.entries.forEach { role ->
                val active = role == pendingRole
                val icon = when (role) {
                    UserRole.Student -> Icons.Outlined.School
                    UserRole.Lecturer -> Icons.Outlined.AutoStories
                    UserRole.UnitLeader -> Icons.Outlined.Layers
                    UserRole.InstitutionLeader -> Icons.Outlined.AccountBalance
                    UserRole.Administrator -> Icons.Outlined.Shield
                }
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(CardRadius))
                        .clickable { pendingRole = role },
                    shape = RoundedCornerShape(CardRadius),
                    color = if (active) role.softBg else MaterialTheme.colorScheme.surface,
                    border = BorderStroke(if (active) 1.5.dp else 1.dp, if (active) role.accent else MaterialTheme.colorScheme.outline)
                ) {
                    Row(
                        modifier = Modifier.padding(14.dp),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            modifier = Modifier
                                .size(42.dp)
                                .clip(RoundedCornerShape(CardRadius))
                                .background(role.softBg)
                                .border(1.dp, role.borderColor, RoundedCornerShape(CardRadius)),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(icon, null, tint = role.accent, modifier = Modifier.size(19.dp))
                        }
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(role.title, fontSize = 14.sp, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onSurface)
                                SiakaBadge(role.code, role.accent, role.softBg, mono = true)
                            }
                            Text(role.description, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Box(
                            modifier = Modifier
                                .size(22.dp)
                                .clip(CircleShape)
                                .background(if (active) role.accent else MaterialTheme.colorScheme.surface)
                                .border(1.5.dp, if (active) role.accent else BorderStrongLight, CircleShape),
                            contentAlignment = Alignment.Center
                        ) {
                            if (active) {
                                Icon(Icons.Outlined.Check, null, tint = Color.White, modifier = Modifier.size(13.dp))
                            }
                        }
                    }
                }
            }
        }

        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(CardRadius),
            color = LocalSiakaPalette.current.skySoft,
            border = BorderStroke(1.dp, SkyBorder)
        ) {
            Text(
                text = "Switching roles updates navigation permissions immediately inside your HttpOnly session without signing out.",
                fontSize = 11.sp,
                lineHeight = 16.sp,
                color = LocalSiakaPalette.current.skyText,
                modifier = Modifier.padding(12.dp)
            )
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(46.dp)
                .clip(RoundedCornerShape(CardRadius))
                .background(Brush.horizontalGradient(listOf(EmeraldPrimary, TealAccent)))
                .clickable { onSelectRole(pendingRole) },
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = "OPEN SELECTED WORKSPACE",
                color = Color.White,
                fontSize = 12.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 1.1.sp
            )
        }
    }
}

@Preview(showBackground = true, widthDp = 412, heightDp = 915)
@Composable
private fun RoleSwitcherPreview() {
    XsiaXarxTheme {
        RoleSwitcherScreen(UserRole.Student, {}, {})
    }
}
