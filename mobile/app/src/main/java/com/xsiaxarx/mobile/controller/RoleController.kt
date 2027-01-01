package com.xsiaxarx.mobile.controller

import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.UserRole

/** Manages role switching, role permissions, and role-specific bottom navigation tabs (MVC Controller). */
class RoleController {
    fun tabsForRole(role: UserRole): List<RoleTab> = when (role) {
        UserRole.Student -> listOf(RoleTab.Home, RoleTab.Academic, RoleTab.Scan, RoleTab.Profile)
        UserRole.Lecturer -> listOf(RoleTab.Home, RoleTab.Classes, RoleTab.Scan, RoleTab.Profile)
        UserRole.UnitLeader -> listOf(RoleTab.Home, RoleTab.Classes, RoleTab.Grades, RoleTab.Profile)
        UserRole.InstitutionLeader -> listOf(RoleTab.Home, RoleTab.Programs, RoleTab.Trends, RoleTab.Profile)
        UserRole.Administrator -> listOf(RoleTab.Home, RoleTab.Modules, RoleTab.Feeder, RoleTab.Profile)
    }

    fun openSwitcher(state: AppUiState): AppUiState =
        state.copy(showRoleSwitcher = true, showSearchDialog = false)

    fun closeSwitcher(state: AppUiState): AppUiState =
        state.copy(showRoleSwitcher = false)

    fun switchRole(state: AppUiState, role: UserRole): AppUiState =
        state.copy(
            activeRole = role,
            selectedTab = RoleTab.Home,
            showRoleSwitcher = false,
            showSearchDialog = false,
            activeQrClass = null,
            statusMessage = "Switched to ${role.title} (${role.code})"
        )

    fun selectTab(state: AppUiState, tab: RoleTab): AppUiState =
        state.copy(
            selectedTab = tab,
            showRoleSwitcher = false,
            statusMessage = null
        )
}
