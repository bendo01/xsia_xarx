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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.BackendRoleItem
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.components.visualTokens
import com.xsiaxarx.mobile.view.theme.BorderStrongLight
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SkyBorder
import com.xsiaxarx.mobile.view.theme.TealAccent

@Composable
fun RoleSwitcherScreen(
    state: AppUiState,
    onSelectBackendRole: (BackendRoleItem) -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val roles = state.availableRoles
    var pendingId by remember(state.activeBackendRoleId) { mutableStateOf(state.activeBackendRoleId ?: roles.firstOrNull()?.id) }

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Switch Active Role", fontSize = 20.sp, fontWeight = FontWeight.Bold)
                Text("${roles.size} ROLES ASSIGNED TO ${state.currentUser?.email ?: ""}".uppercase(), fontSize = 10.sp, fontWeight = FontWeight.SemiBold, fontFamily = FontFamily.Monospace, letterSpacing = 0.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Surface(
                modifier = Modifier.size(32.dp).clip(RoundedCornerShape(CardRadius)).clickable(onClick = onDismiss),
                shape = RoundedCornerShape(CardRadius),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
            ) {
                Box(contentAlignment = Alignment.Center) { Icon(Icons.Outlined.Close, "Close", modifier = Modifier.size(16.dp)) }
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            roles.forEach { item ->
                val tokens = item.mappedRole.visualTokens()
                val active = item.id == pendingId
                val icon = when (item.mappedRole) {
                    UserRole.Student -> Icons.Outlined.School
                    UserRole.Lecturer -> Icons.Outlined.AutoStories
                    UserRole.UnitLeader -> Icons.Outlined.Layers
                    UserRole.InstitutionLeader -> Icons.Outlined.AccountBalance
                    UserRole.Administrator -> Icons.Outlined.Shield
                }
                Surface(
                    modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(CardRadius)).clickable { pendingId = item.id },
                    shape = RoundedCornerShape(CardRadius),
                    color = if (active) tokens.softBg else MaterialTheme.colorScheme.surface,
                    border = BorderStroke(if (active) 1.5.dp else 1.dp, if (active) tokens.solid else MaterialTheme.colorScheme.outline)
                ) {
                    Row(Modifier.padding(14.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                        Box(
                            Modifier.size(42.dp).clip(RoundedCornerShape(CardRadius)).background(tokens.softBg).border(1.dp, tokens.border, RoundedCornerShape(CardRadius)),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(icon, null, tint = tokens.text, modifier = Modifier.size(19.dp))
                        }
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                Text(item.name, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                                SiakaBadge(item.mappedRole.code, tokens.text, tokens.softBg, mono = true)
                            }
                            Text(
                                item.roleableId?.let { "ID: ${it.take(8)}…  •  ${item.mappedRole.title}" } ?: item.mappedRole.description,
                                fontSize = 11.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                        Box(
                            Modifier.size(22.dp).clip(CircleShape)
                                .background(if (active) tokens.solid else MaterialTheme.colorScheme.surface)
                                .border(1.5.dp, if (active) tokens.solid else BorderStrongLight, CircleShape),
                            contentAlignment = Alignment.Center
                        ) {
                            if (active) Icon(Icons.Outlined.Check, null, tint = Color.White, modifier = Modifier.size(13.dp))
                        }
                    }
                }
            }
        }

        Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = palette.skySoft, border = BorderStroke(1.dp, SkyBorder)) {
            Text(
                "Switching roles calls POST /api/v1/user/set_current_role and reloads live data for that workspace.",
                fontSize = 11.sp,
                lineHeight = 16.sp,
                color = palette.skyText,
                modifier = Modifier.padding(12.dp)
            )
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(46.dp)
                .clip(RoundedCornerShape(CardRadius))
                .background(Brush.horizontalGradient(listOf(EmeraldPrimary, TealAccent)))
                .clickable {
                    roles.firstOrNull { it.id == pendingId }?.let(onSelectBackendRole)
                },
            contentAlignment = Alignment.Center
        ) {
            Text("OPEN SELECTED WORKSPACE", color = Color.White, fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.1.sp)
        }
    }
}
