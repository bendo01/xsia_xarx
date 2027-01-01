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
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.LightMode
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.MailOutline
import androidx.compose.material.icons.outlined.Send
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.ServerEnvironment
import com.xsiaxarx.mobile.view.components.SiakaBadge
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.CardRadius
import com.xsiaxarx.mobile.view.theme.DangerBorder
import com.xsiaxarx.mobile.view.theme.EmeraldLight
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.EmeraldTint
import com.xsiaxarx.mobile.view.theme.LocalDarkTheme
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.TealAccent

/** Stateless MVC View mirroring web_app AuthShell.tsx + login_with_session.tsx */
@Composable
fun LoginScreen(
    state: AppUiState,
    onEmailChanged: (String) -> Unit,
    onPasswordChanged: (String) -> Unit,
    onTogglePasswordVisibility: () -> Unit,
    onSignIn: () -> Unit,
    onToggleTheme: () -> Unit,
    onToggleLocale: () -> Unit,
    onOpenServerConfig: () -> Unit,
    modifier: Modifier = Modifier
) {
    val palette = LocalSiakaPalette.current
    val isDark = LocalDarkTheme.current

    Box(modifier = modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
        // Ambient emerald / teal / sky glows
        Box(
            Modifier.offset((-70).dp, (-80).dp).size(240.dp).clip(CircleShape)
                .background(TealAccent.copy(alpha = 0.25f)).blur(70.dp)
        )
        Box(
            Modifier.align(Alignment.BottomStart).offset((-80).dp, 40.dp).size(220.dp).clip(CircleShape)
                .background(Color(0xFF3B82F6).copy(alpha = 0.2f)).blur(75.dp)
        )
        Box(
            Modifier.align(Alignment.BottomEnd).offset(60.dp, 40.dp).size(220.dp).clip(CircleShape)
                .background(EmeraldLight.copy(alpha = 0.22f)).blur(75.dp)
        )

        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 18.dp),
            verticalArrangement = Arrangement.spacedBy(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                Surface(
                    modifier = Modifier.size(34.dp).clip(RoundedCornerShape(CardRadius)).clickable(onClick = onToggleTheme),
                    shape = RoundedCornerShape(CardRadius),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            if (isDark) Icons.Outlined.LightMode else Icons.Outlined.DarkMode,
                            "Toggle theme",
                            tint = MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier.size(16.dp)
                        )
                    }
                }
                Spacer(Modifier.size(8.dp))
                Surface(
                    modifier = Modifier.size(34.dp).clip(RoundedCornerShape(CardRadius)).clickable(onClick = onToggleLocale),
                    shape = RoundedCornerShape(CardRadius),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Text(state.locale.code, fontSize = 11.sp, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace)
                    }
                }
            }

            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(CardRadius),
                color = MaterialTheme.colorScheme.surface.copy(alpha = if (isDark) 0.85f else 0.96f),
                border = BorderStroke(1.dp, palette.inputBorder)
            ) {
                Column(
                    modifier = Modifier.padding(24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(14.dp)
                ) {
                    SiakaBadge("SESSION LOGIN", palette.emeraldText, EmeraldTint, palette.emeraldBorder, EmeraldLight, mono = true)

                    Box(
                        modifier = Modifier.size(60.dp).clip(RoundedCornerShape(CardRadius))
                            .background(palette.emeraldSoft).border(1.dp, palette.emeraldBorder, RoundedCornerShape(CardRadius)),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(Icons.Outlined.Shield, null, tint = palette.emeraldText, modifier = Modifier.size(32.dp))
                    }

                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("Session Login", fontSize = 24.sp, fontWeight = FontWeight.Bold)
                        Text("SECURE HTTP-ONLY SESSION", fontSize = 10.sp, fontWeight = FontWeight.SemiBold, fontFamily = FontFamily.Monospace, letterSpacing = 1.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }

                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(CardRadius),
                        color = palette.emeraldSoft,
                        border = BorderStroke(1.dp, EmeraldLight.copy(alpha = 0.25f))
                    ) {
                        Text(
                            "Your session is stored in an encrypted HttpOnly cookie for safer campus access across SIAKA modules.",
                            fontSize = 11.sp,
                            lineHeight = 16.sp,
                            color = palette.emeraldText,
                            modifier = Modifier.padding(12.dp)
                        )
                    }

                    if (state.authError != null) {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(CardRadius),
                            color = palette.dangerSoft,
                            border = BorderStroke(1.dp, DangerBorder)
                        ) {
                            Text(state.authError, fontSize = 12.sp, color = palette.dangerText, modifier = Modifier.padding(10.dp))
                        }
                    }

                    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                        Text("Email Address", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                        OutlinedTextField(
                            value = state.emailInput,
                            onValueChange = onEmailChanged,
                            modifier = Modifier.fillMaxWidth(),
                            singleLine = true,
                            shape = RoundedCornerShape(CardRadius),
                            leadingIcon = { Icon(Icons.Outlined.MailOutline, null, modifier = Modifier.size(17.dp)) },
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email),
                            colors = OutlinedTextFieldDefaults.colors(
                                focusedBorderColor = EmeraldPrimary,
                                unfocusedBorderColor = palette.inputBorder
                            )
                        )
                    }

                    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                        Text("Password", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                        OutlinedTextField(
                            value = state.passwordInput,
                            onValueChange = onPasswordChanged,
                            modifier = Modifier.fillMaxWidth(),
                            singleLine = true,
                            shape = RoundedCornerShape(CardRadius),
                            leadingIcon = { Icon(Icons.Outlined.Lock, null, modifier = Modifier.size(17.dp)) },
                            trailingIcon = {
                                IconButton(onClick = onTogglePasswordVisibility) {
                                    Icon(
                                        if (state.passwordVisible) Icons.Outlined.Visibility else Icons.Outlined.VisibilityOff,
                                        "Toggle password",
                                        modifier = Modifier.size(17.dp)
                                    )
                                }
                            },
                            visualTransformation = if (state.passwordVisible) VisualTransformation.None else PasswordVisualTransformation(),
                            colors = OutlinedTextFieldDefaults.colors(
                                focusedBorderColor = EmeraldPrimary,
                                unfocusedBorderColor = palette.inputBorder
                            )
                        )
                    }

                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text("Request Account", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text("Forgot Password?", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = palette.emeraldText)
                    }

                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(46.dp)
                            .clip(RoundedCornerShape(CardRadius))
                            .background(Brush.horizontalGradient(listOf(EmeraldPrimary, TealAccent)))
                            .clickable(enabled = !state.isSubmittingLogin, onClick = onSignIn),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = if (state.isSubmittingLogin) "SIGNING IN..." else "START SESSION",
                            color = Color.White,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 1.4.sp
                        )
                    }

                    HorizontalDivider(color = MaterialTheme.colorScheme.outline)

                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Outlined.Send, null, tint = palette.skyText, modifier = Modifier.size(13.dp))
                            Text("Telegram Bot Guide", fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = palette.skyText)
                        }
                        Text("Home", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }

            val isProd = state.serverConfig.environment == ServerEnvironment.PRODUCTION
            SiakaBadge(
                label = "${state.serverConfig.environment.shortLabel}  •  ${state.serverConfig.hostSummary}",
                textColor = if (isProd) palette.emeraldText else palette.amberText,
                backgroundColor = if (isProd) palette.emeraldSoft else palette.amberSoft,
                borderColor = if (isProd) palette.emeraldBorder else AmberBorder,
                dotColor = if (isProd) EmeraldLight else palette.amberText,
                mono = true,
                modifier = Modifier.clickable(onClick = onOpenServerConfig)
            )
        }
    }
}
