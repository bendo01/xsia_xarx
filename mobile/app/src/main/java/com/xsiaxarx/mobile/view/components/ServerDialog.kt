package com.xsiaxarx.mobile.view.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.ServerConfig
import com.xsiaxarx.mobile.model.ServerEnvironment
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.SkyBorder

@Composable
fun ServerConfigDialog(
    current: ServerConfig,
    customDraft: String,
    errorText: String?,
    onSelectPreset: (ServerEnvironment) -> Unit,
    onCustomDraftChange: (String) -> Unit,
    onApplyCustom: () -> Unit,
    onDismiss: () -> Unit
) {
    val palette = LocalSiakaPalette.current

    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = MaterialTheme.colorScheme.surface,
        title = {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Server Endpoint", fontSize = 17.sp, fontWeight = FontWeight.Bold)
                Text(
                    "Choose Local Dev, Production, or Custom LAN URL",
                    fontSize = 11.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                PresetOptionCard(
                    title = ServerEnvironment.LOCAL_DEV.label,
                    url = ServerEnvironment.LOCAL_DEV.defaultApiUrl,
                    badge = "DEV",
                    selected = current.environment == ServerEnvironment.LOCAL_DEV,
                    accentText = palette.amberText,
                    accentSoft = palette.amberSoft,
                    accentBorder = AmberBorder,
                    onClick = { onSelectPreset(ServerEnvironment.LOCAL_DEV) }
                )
                PresetOptionCard(
                    title = ServerEnvironment.PRODUCTION.label,
                    url = ServerEnvironment.PRODUCTION.defaultApiUrl,
                    badge = "PROD",
                    selected = current.environment == ServerEnvironment.PRODUCTION,
                    accentText = palette.emeraldText,
                    accentSoft = palette.emeraldSoft,
                    accentBorder = EmeraldBorder,
                    onClick = { onSelectPreset(ServerEnvironment.PRODUCTION) }
                )
                Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    Text(
                        "CUSTOM URL (PHYSICAL DEVICE / STAGING)",
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold,
                        fontFamily = FontFamily.Monospace,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    OutlinedTextField(
                        value = customDraft,
                        onValueChange = onCustomDraftChange,
                        placeholder = { Text("http://192.168.1.10:5800/api/v1") },
                        singleLine = true,
                        isError = errorText != null,
                        shape = RoundedCornerShape(CardRadius),
                        modifier = Modifier.fillMaxWidth()
                    )
                    if (errorText != null) {
                        Text(errorText, fontSize = 11.sp, color = palette.dangerText)
                    } else {
                        Text(
                            "WebSocket URL auto-derives (/realtime/ws).",
                            fontSize = 10.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
            }
        },
        confirmButton = {
            Button(
                onClick = onApplyCustom,
                shape = RoundedCornerShape(CardRadius),
                colors = ButtonDefaults.buttonColors(containerColor = EmeraldPrimary)
            ) {
                Text("USE CUSTOM URL")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Close") }
        }
    )
}

@Composable
private fun PresetOptionCard(
    title: String,
    url: String,
    badge: String,
    selected: Boolean,
    accentText: androidx.compose.ui.graphics.Color,
    accentSoft: androidx.compose.ui.graphics.Color,
    accentBorder: androidx.compose.ui.graphics.Color,
    onClick: () -> Unit
) {
    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(CardRadius))
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(CardRadius),
        color = if (selected) accentSoft else MaterialTheme.colorScheme.surfaceVariant,
        border = BorderStroke(if (selected) 1.5.dp else 1.dp, if (selected) accentBorder else MaterialTheme.colorScheme.outline)
    ) {
        Row(
            modifier = Modifier.padding(11.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                Text(url, fontSize = 10.sp, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            SiakaBadge(
                label = if (selected) "ACTIVE" else badge,
                textColor = accentText,
                backgroundColor = accentSoft,
                borderColor = if (selected) accentBorder else SkyBorder.copy(alpha = 0f),
                mono = true
            )
        }
    }
}
