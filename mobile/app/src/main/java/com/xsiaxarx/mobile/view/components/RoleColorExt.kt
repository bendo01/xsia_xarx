package com.xsiaxarx.mobile.view.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.theme.AmberBorder
import com.xsiaxarx.mobile.view.theme.AmberWarning
import com.xsiaxarx.mobile.view.theme.EmeraldBorder
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.IndigoBorder
import com.xsiaxarx.mobile.view.theme.IndigoTrend
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.TealAccent
import com.xsiaxarx.mobile.view.theme.TealBorder
import com.xsiaxarx.mobile.view.theme.VioletAdmin
import com.xsiaxarx.mobile.view.theme.VioletBorder

data class RoleVisualTokens(
    val solid: Color,
    val text: Color,
    val softBg: Color,
    val border: Color
)

@Composable
fun UserRole.visualTokens(): RoleVisualTokens {
    val p = LocalSiakaPalette.current
    return when (this) {
        UserRole.Student -> RoleVisualTokens(EmeraldPrimary, p.emeraldText, p.emeraldSoft, EmeraldBorder)
        UserRole.Lecturer -> RoleVisualTokens(TealAccent, p.tealText, p.tealSoft, TealBorder)
        UserRole.UnitLeader -> RoleVisualTokens(IndigoTrend, p.indigoText, p.indigoSoft, IndigoBorder)
        UserRole.InstitutionLeader -> RoleVisualTokens(AmberWarning, p.amberText, p.amberSoft, AmberBorder)
        UserRole.Administrator -> RoleVisualTokens(VioletAdmin, p.violetText, p.violetSoft, VioletBorder)
    }
}
