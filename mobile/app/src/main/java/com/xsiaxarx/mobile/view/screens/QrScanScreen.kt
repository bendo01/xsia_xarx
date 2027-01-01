package com.xsiaxarx.mobile.view.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.material.icons.outlined.LocationOn
import androidx.compose.material.icons.outlined.PhotoCamera
import androidx.compose.material.icons.outlined.QrCode2
import androidx.compose.material.icons.outlined.Schedule
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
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
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.AttendanceStatus
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.DarkCameraSurface
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldLight
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.TealAccent

@Composable
fun QrScanScreen(
    state: AppUiState,
    onOpenManualDialog: () -> Unit,
    onDismissManualDialog: () -> Unit,
    onManualCodeChange: (String) -> Unit,
    onSubmitManual: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current

    if (state.showManualQrDialog) {
        AlertDialog(
            onDismissRequest = onDismissManualDialog,
            containerColor = MaterialTheme.colorScheme.surface,
            title = { Text("Enter Session PIN", fontSize = 17.sp, fontWeight = FontWeight.Bold) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Type the 6-digit token displayed on the lecturer's screen for INF-301.", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    OutlinedTextField(
                        value = state.manualQrCode,
                        onValueChange = onManualCodeChange,
                        placeholder = { Text("e.g. 748291") },
                        singleLine = true,
                        shape = RoundedCornerShape(CardRadius),
                        modifier = Modifier.fillMaxWidth()
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = onSubmitManual,
                    shape = RoundedCornerShape(CardRadius),
                    colors = ButtonDefaults.buttonColors(containerColor = EmeraldPrimary)
                ) { Text("CHECK IN") }
            },
            dismissButton = {
                TextButton(onClick = onDismissManualDialog) { Text("Cancel") }
            }
        )
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Column {
                Text("Attendance QR Scan", fontSize = 19.sp, fontWeight = FontWeight.Bold)
                Text("Scan lecturer's session QR to check in", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            SiakaBadge("LIVE", palette.emeraldText, EmeraldTint, EmeraldBorder, EmeraldLight, mono = true)
        }

        Surface(
            modifier = Modifier.fillMaxWidth().height(264.dp),
            shape = RoundedCornerShape(CardRadius),
            color = DarkCameraSurface,
            border = BorderStroke(1.dp, EmeraldBorder)
        ) {
            Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
                Box(
                    modifier = Modifier.size(168.dp).clip(RoundedCornerShape(CardRadius))
                        .background(EmeraldLight.copy(alpha = 0.06f))
                        .border(2.dp, EmeraldLight, RoundedCornerShape(CardRadius)),
                    contentAlignment = Alignment.Center
                ) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Icon(Icons.Outlined.QrCode2, null, tint = Color(0xFF34D399).copy(alpha = 0.55f), modifier = Modifier.size(80.dp))
                        Box(Modifier.width(140.dp).height(2.dp).background(EmeraldLight))
                    }
                }
                Spacer(Modifier.height(10.dp))
                Text("Align QR code inside the frame", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = Color(0xFFE2E8F0))
                Spacer(Modifier.height(4.dp))
                Text("CAMERA READY • HTTPS SESSION", fontSize = 9.sp, fontWeight = FontWeight.SemiBold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = Color(0xFF34D399))
            }
        }

        Surface(Modifier.fillMaxWidth(), shape = RoundedCornerShape(CardRadius), color = palette.emeraldSoft, border = BorderStroke(1.dp, EmeraldBorder)) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("CURRENT SESSION", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = palette.emeraldText)
                    SiakaBadge("OPEN", palette.emeraldText, EmeraldTint, mono = true)
                }
                Text("INF-301 · Distributed Systems", fontSize = 14.sp, fontWeight = FontWeight.Bold)
                Row(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Outlined.Schedule, null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(12.dp))
                        Text("08:00 – 09:40", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Outlined.LocationOn, null, tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.size(12.dp))
                        Text("Hall B • Room 302", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(44.dp)
                .clip(RoundedCornerShape(CardRadius))
                .background(Brush.horizontalGradient(listOf(EmeraldPrimary, TealAccent)))
                .clickable(onClick = onOpenManualDialog),
            contentAlignment = Alignment.Center
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Icon(Icons.Outlined.PhotoCamera, null, tint = Color.White, modifier = Modifier.size(16.dp))
                Text("ENTER CODE MANUALLY", color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp)
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("RECENT ATTENDANCE", fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, letterSpacing = 0.8.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            state.attendanceLogs.forEach { log ->
                val isPresent = log.status == AttendanceStatus.PRESENT
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(CardRadius),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                ) {
                    Row(Modifier.padding(12.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text(log.code, fontSize = 10.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace, color = palette.emeraldText)
                                Text(log.timestamp, fontSize = 10.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            Text(log.title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        }
                        SiakaBadge(
                            log.status.name,
                            if (isPresent) palette.emeraldText else palette.amberText,
                            if (isPresent) EmeraldTint else palette.amberSoft,
                            mono = true
                        )
                    }
                }
            }
        }
    }
}
