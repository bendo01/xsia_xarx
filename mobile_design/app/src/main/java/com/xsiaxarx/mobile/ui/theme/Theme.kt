package com.xsiaxarx.mobile.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

// Signature web_app geometry: Tailwind rounded-xs = 4.dp
val CardRadius = 4.dp

val LocalDarkTheme = staticCompositionLocalOf { true }

data class SiakaPalette(
    val emeraldText: Color,
    val emeraldSoft: Color,
    val emeraldBorder: Color,
    val tealText: Color,
    val tealSoft: Color,
    val skyText: Color,
    val skySoft: Color,
    val indigoText: Color,
    val indigoSoft: Color,
    val amberText: Color,
    val amberSoft: Color,
    val violetText: Color,
    val violetSoft: Color,
    val dangerText: Color,
    val dangerSoft: Color,
    val inputBorder: Color
)

private val LightSiakaPalette = SiakaPalette(
    emeraldText = EmeraldDark,
    emeraldSoft = EmeraldSoft,
    emeraldBorder = EmeraldBorder,
    tealText = TealAccent,
    tealSoft = TealSoft,
    skyText = SkyDark,
    skySoft = SkySoft,
    indigoText = IndigoTrend,
    indigoSoft = IndigoSoft,
    amberText = AmberWarning,
    amberSoft = AmberSoft,
    violetText = VioletAdmin,
    violetSoft = VioletSoft,
    dangerText = DangerRed,
    dangerSoft = DangerSoft,
    inputBorder = BorderStrongLight
)

private val DarkSiakaPalette = SiakaPalette(
    emeraldText = Color(0xFF6EE7B7),  // emerald-300
    emeraldSoft = Color(0x4D064E3B),  // emerald-950/30
    emeraldBorder = Color(0x4D10B981),
    tealText = Color(0xFF2DD4BF),     // teal-400
    tealSoft = Color(0x4D134E4A),
    skyText = Color(0xFF7DD3FC),      // sky-300
    skySoft = Color(0x4D0C4A6E),
    indigoText = Color(0xFF818CF8),   // indigo-400
    indigoSoft = Color(0x4D312E81),
    amberText = Color(0xFFFBBF24),    // amber-400
    amberSoft = Color(0x4D78350F),
    violetText = Color(0xFFA78BFA),   // violet-400
    violetSoft = Color(0x4D4C1D95),
    dangerText = Color(0xFFFCA5A5),   // red-300
    dangerSoft = Color(0x4D7F1D1D),
    inputBorder = Color(0x3310B981)   // emerald-500/20 (AuthShell dark border)
)

val LocalSiakaPalette = staticCompositionLocalOf { DarkSiakaPalette }

private val LightColorScheme = lightColorScheme(
    primary = EmeraldPrimary,
    onPrimary = Color.White,
    primaryContainer = EmeraldSoft,
    onPrimaryContainer = EmeraldDark,
    secondary = TealAccent,
    onSecondary = Color.White,
    background = BackgroundLight,
    onBackground = ForegroundLight,
    surface = SurfaceLight,
    onSurface = ForegroundLight,
    surfaceVariant = MutedLight,
    onSurfaceVariant = MutedForegroundLight,
    outline = BorderLight,
    error = DangerRed,
    errorContainer = DangerSoft,
    onErrorContainer = DangerRed
)

private val DarkColorScheme = darkColorScheme(
    primary = EmeraldLight,
    onPrimary = Color.White,
    primaryContainer = Color(0xFF064E3B),
    onPrimaryContainer = Color(0xFF6EE7B7),
    secondary = TealAccent,
    background = BackgroundDark,
    onBackground = ForegroundDark,
    surface = SurfaceDark,
    onSurface = ForegroundDark,
    surfaceVariant = MutedDark,
    onSurfaceVariant = MutedForegroundDark,
    outline = BorderDark,
    error = Color(0xFFFCA5A5)
)

@Composable
fun XsiaXarxTheme(
    darkTheme: Boolean = true,
    content: @Composable () -> Unit
) {
    CompositionLocalProvider(
        LocalDarkTheme provides darkTheme,
        LocalSiakaPalette provides if (darkTheme) DarkSiakaPalette else LightSiakaPalette
    ) {
        MaterialTheme(
            colorScheme = if (darkTheme) DarkColorScheme else LightColorScheme,
            typography = XsiaXarxTypography,
            content = content
        )
    }
}
