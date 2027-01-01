package com.xsiaxarx.mobile.controller

import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.UserRole

/** Handles authentication, input validation, and session reset (MVC Controller). */
class AuthController {
    fun updateEmail(state: AppUiState, email: String): AppUiState =
        state.copy(emailInput = email, authError = null)

    fun updatePassword(state: AppUiState, password: String): AppUiState =
        state.copy(passwordInput = password, authError = null)

    fun togglePasswordVisibility(state: AppUiState): AppUiState =
        state.copy(passwordVisible = !state.passwordVisible)

    fun signIn(state: AppUiState): AppUiState {
        val email = state.emailInput.trim()
        if (email.isEmpty() || !email.contains("@")) {
            return state.copy(authError = "Please enter a valid institutional email address.")
        }
        if (state.passwordInput.length < 4) {
            return state.copy(authError = "Password must be at least 4 characters.")
        }
        return state.copy(
            isAuthenticated = true,
            authError = null,
            activeRole = UserRole.Student,
            selectedTab = RoleTab.Home,
            showRoleSwitcher = false,
            statusMessage = null
        )
    }

    fun signOut(state: AppUiState): AppUiState =
        state.copy(
            isAuthenticated = false,
            showRoleSwitcher = false,
            showSearchDialog = false,
            activeQrClass = null,
            showManualQrDialog = false,
            authError = null,
            statusMessage = null
        )
}
