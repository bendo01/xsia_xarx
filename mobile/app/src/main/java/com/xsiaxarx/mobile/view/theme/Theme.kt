package com.xsiaxarx.mobile.view.theme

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
    val gradeABg: Color,
    val gradeAFg: Color,
    val gradeBBg: Color,
    val gradeBFg: Color,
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
    gradeABg = GradeALightBg,
    gradeAFg = GradeALightFg,
    gradeBBg = GradeBLightBg,
    gradeBFg = GradeBLightFg,
    inputBorder = BorderStrongLight
)

private val DarkSiakaPalette = SiakaPalette(
    emeraldText = Color(0xFF6EE7B7),
    emeraldSoft = Color(0x4D064E3B),
    emeraldBorder = Color(0x4D10B981),
    tealText = Color(0xFF5EEAD4),
    tealSoft = Color(0x66134E4A),
    skyText = Color(0xFF7DD3FC),
    skySoft = Color(0x4D0C4A6E),
    indigoText = Color(0xFFA5B4FC),
    indigoSoft = Color(0x66312E81),
    amberText = Color(0xFFFCD34D),
    amberSoft = Color(0x6678350F),
    violetText = Color(0xFFC4B5FD),
    violetSoft = Color(0x664C1D95),
    dangerText = Color(0xFFFCA5A5),
    dangerSoft = Color(0x4D7F1D1D),
    gradeABg = GradeADarkBg,
    gradeAFg = GradeADarkFg,
    gradeBBg = GradeBDarkBg,
    gradeBFg = GradeBDarkFg,
    inputBorder = Color(0x3310B981)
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
