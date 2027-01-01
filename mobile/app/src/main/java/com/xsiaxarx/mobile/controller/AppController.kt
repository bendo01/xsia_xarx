package com.xsiaxarx.mobile.controller

import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import com.xsiaxarx.mobile.model.ApiException
import com.xsiaxarx.mobile.model.AppLocale
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.BackendRoleItem
import com.xsiaxarx.mobile.model.ProgramScorecardItem
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.ScorecardFilter
import com.xsiaxarx.mobile.model.ServerEnvironment
import com.xsiaxarx.mobile.model.SiakaApiClient
import com.xsiaxarx.mobile.model.SyncStatus
import com.xsiaxarx.mobile.model.TeachingClassItem
import com.xsiaxarx.mobile.model.UserRole
import java.util.concurrent.Executors

/**
 * Main MVC Controller facade wired to the live Rust Salvo API (/api/v1).
 * Executes network calls off the main thread and pushes immutable AppUiState updates to Views.
 */
class AppController(
    initialState: AppUiState = AppUiState()
) {
    private val roleController = RoleController()
    private val studentController = StudentController()
    private val staffController = StaffController()
    private val serverController = ServerController()

    private val executor = Executors.newCachedThreadPool()
    private val mainHandler = Handler(Looper.getMainLooper())

    private val _state = mutableStateOf(initialState)
    val state: State<AppUiState> = _state

    private inline fun update(transform: (AppUiState) -> AppUiState) {
        _state.value = transform(_state.value)
    }

    private fun postMain(block: () -> Unit) {
        mainHandler.post(block)
    }

    // Theme, locale & command search
    fun toggleTheme() = update { it.copy(isDarkTheme = !it.isDarkTheme) }
    fun toggleLocale() = update { it.copy(locale = if (it.locale == AppLocale.EN) AppLocale.ID else AppLocale.EN) }
    fun openSearch() = update { it.copy(showSearchDialog = true, searchQuery = "") }
    fun dismissSearch() = update { it.copy(showSearchDialog = false, searchQuery = "") }
    fun updateSearchQuery(query: String) = update { it.copy(searchQuery = query) }
    fun clearStatusMessage() = update { it.copy(statusMessage = null) }

    // Auth (live POST /api/v1/login)
    fun onEmailChanged(email: String) = update { it.copy(emailInput = email, authError = null) }
    fun onPasswordChanged(password: String) = update { it.copy(passwordInput = password, authError = null) }
    fun onTogglePasswordVisibility() = update { it.copy(passwordVisible = !it.passwordVisible) }

    fun onSignIn() {
        val current = _state.value
        val email = current.emailInput.trim()
        val password = current.passwordInput
        if (email.isEmpty() || !email.contains("@")) {
            update { it.copy(authError = "Please enter a valid institutional email address.") }
            return
        }
        if (password.isBlank()) {
            update { it.copy(authError = "Please enter your password.") }
            return
        }
        val apiUrl = current.serverConfig.apiBaseUrl
        update { it.copy(isSubmittingLogin = true, authError = null) }

        executor.execute {
            try {
                val res = SiakaApiClient.login(apiUrl, email, password)
                val initialBackendRole = res.roles.firstOrNull { it.id == res.user.currentRoleId }
                    ?: res.roles.firstOrNull()
                val mappedRole = initialBackendRole?.mappedRole ?: UserRole.Student

                postMain {
                    update {
                        it.copy(
                            isSubmittingLogin = false,
                            isAuthenticated = true,
                            authError = null,
                            authToken = res.token,
                            currentUser = res.user,
                            availableRoles = res.roles,
                            activeBackendRoleId = initialBackendRole?.id,
                            activeRole = mappedRole,
                            selectedTab = RoleTab.Home,
                            showRoleSwitcher = false,
                            dataError = null,
                            statusMessage = "Signed in as ${res.user.name}"
                        )
                    }
                    if (initialBackendRole != null) {
                        loadRoleData(initialBackendRole)
                    }
                }
            } catch (e: Exception) {
                val message = when (e) {
                    is ApiException -> e.message
                    else -> "Cannot reach server at $apiUrl (${e.javaClass.simpleName})"
                }
                postMain {
                    update { it.copy(isSubmittingLogin = false, authError = message) }
                }
            }
        }
    }

    fun onSignOut() {
        update {
            AppUiState(
                isDarkTheme = it.isDarkTheme,
                locale = it.locale,
                serverConfig = it.serverConfig,
                customUrlDraft = it.customUrlDraft
            )
        }
    }

    // Roles & navigation
    fun tabsForActiveRole(): List<RoleTab> = roleController.tabsForRole(_state.value.activeRole)
    fun onOpenRoleSwitcher() = update { roleController.openSwitcher(it) }
    fun onCloseRoleSwitcher() = update { roleController.closeSwitcher(it) }
    fun onSelectTab(tab: RoleTab) = update { roleController.selectTab(it, tab) }

    fun onSwitchRole(role: UserRole) {
        val backendRole = _state.value.availableRoles.firstOrNull { it.mappedRole == role }
        if (backendRole != null) {
            onSwitchBackendRole(backendRole)
        } else {
            update { it.copy(statusMessage = "Account does not have a ${role.title} role.") }
        }
    }

    fun onSwitchBackendRole(roleItem: BackendRoleItem) {
        update {
            it.copy(
                activeBackendRoleId = roleItem.id,
                activeRole = roleItem.mappedRole,
                selectedTab = RoleTab.Home,
                showRoleSwitcher = false,
                showSearchDialog = false,
                dataError = null,
                statusMessage = "Switched to ${roleItem.name}"
            )
        }
        loadRoleData(roleItem)
    }

    fun refreshActiveRole() {
        _state.value.activeBackendRole?.let { loadRoleData(it) }
    }

    /** Executes an authenticated read; if 403 and the user owns an Administrator role, reads via their own Admin scope and restores. */
    private fun <T> fetchWithRoleFallback(
        apiUrl: String,
        token: String,
        targetRole: BackendRoleItem,
        adminRole: BackendRoleItem?,
        fetcher: () -> T
    ): T {
        return try {
            fetcher()
        } catch (e: ApiException) {
            if (e.statusCode == 403 && adminRole != null && adminRole.id != targetRole.id) {
                SiakaApiClient.setCurrentRole(apiUrl, token, adminRole.id)
                try {
                    fetcher()
                } finally {
                    runCatching { SiakaApiClient.setCurrentRole(apiUrl, token, targetRole.id) }
                }
            } else {
                throw e
            }
        }
    }

    private fun loadRoleData(roleItem: BackendRoleItem) {
        val snapshot = _state.value
        val token = snapshot.authToken ?: return
        val apiUrl = snapshot.serverConfig.apiBaseUrl
        val adminRole = snapshot.availableRoles.firstOrNull { it.mappedRole == UserRole.Administrator }

        update { it.copy(isLoadingData = true, dataError = null) }

        executor.execute {
            try {
                // Keep backend DataScope aligned with the selected role
                runCatching { SiakaApiClient.setCurrentRole(apiUrl, token, roleItem.id) }

                when (roleItem.mappedRole) {
                    UserRole.Administrator -> {
                        val payload = SiakaApiClient.fetchAdminDashboard(apiUrl, token)
                        postMain {
                            update {
                                it.copy(
                                    isLoadingData = false,
                                    adminCounts = payload.counts,
                                    feederParity = payload.parity,
                                    systemEvents = payload.events,
                                    syncStatus = SyncStatus.ONLINE
                                )
                            }
                        }
                    }

                    UserRole.InstitutionLeader -> {
                        val instId = roleItem.institutionId
                            ?: roleItem.roleableId?.let { sid ->
                                runCatching {
                                    fetchWithRoleFallback(apiUrl, token, roleItem, adminRole) {
                                        SiakaApiClient.resolveStaffUnitAndInstitution(apiUrl, token, sid).second
                                    }
                                }.getOrNull()
                            }
                            ?: "ed7e8c02-451b-4548-aa81-26b8d0b7fdec"
                        val payload = fetchWithRoleFallback(apiUrl, token, roleItem, adminRole) {
                            SiakaApiClient.fetchInstitutionDashboard(apiUrl, token, instId)
                        }
                        postMain {
                            update {
                                it.copy(
                                    isLoadingData = false,
                                    institutionTotals = payload.totals,
                                    rectoratTrend = payload.trend,
                                    programScorecards = payload.scorecards
                                )
                            }
                        }
                    }

                    UserRole.Lecturer -> {
                        val lecId = roleItem.roleableId
                            ?: throw ApiException(400, "No lecturer ID linked to this role.")
                        val payload = fetchWithRoleFallback(apiUrl, token, roleItem, adminRole) {
                            SiakaApiClient.fetchLecturerDashboard(apiUrl, token, lecId)
                        }
                        postMain {
                            update {
                                it.copy(
                                    isLoadingData = false,
                                    lecturerTotals = payload.totals,
                                    lecturerTrend = payload.trend,
                                    lecturerTopCourses = payload.topCourses,
                                    teachingClasses = payload.classes,
                                    activeQrClass = payload.classes.firstOrNull()
                                )
                            }
                        }
                    }

                    UserRole.Student -> {
                        val stdId = roleItem.roleableId
                            ?: throw ApiException(400, "No student ID linked to this role.")
                        val payload = fetchWithRoleFallback(apiUrl, token, roleItem, adminRole) {
                            SiakaApiClient.fetchStudentDashboard(apiUrl, token, stdId)
                        }
                        postMain {
                            update {
                                it.copy(
                                    isLoadingData = false,
                                    studentMetrics = payload.metrics,
                                    studentTrend = payload.trend,
                                    semesterHistory = payload.history
                                )
                            }
                        }
                    }

                    UserRole.UnitLeader -> {
                        val resolved = roleItem.unitId ?: roleItem.roleableId?.let { sid ->
                            runCatching {
                                fetchWithRoleFallback(apiUrl, token, roleItem, adminRole) {
                                    SiakaApiClient.resolveStaffUnitAndInstitution(apiUrl, token, sid).first
                                }
                            }.getOrNull()
                        } ?: throw ApiException(400, "No unit ID linked to this role.")
                        val payload = fetchWithRoleFallback(apiUrl, token, roleItem, adminRole) {
                            SiakaApiClient.fetchUnitDashboard(apiUrl, token, resolved)
                        }
                        postMain {
                            update {
                                it.copy(
                                    isLoadingData = false,
                                    unitName = payload.unitName,
                                    unitCode = payload.unitCode,
                                    unitHealth = payload.health
                                )
                            }
                        }
                    }
                }
            } catch (e: Exception) {
                val msg = when (e) {
                    is ApiException -> "${e.message} (HTTP ${e.statusCode})"
                    else -> e.message ?: "Failed to load data from server"
                }
                postMain {
                    update { it.copy(isLoadingData = false, dataError = msg) }
                }
            }
        }
    }

    // Student UI actions
    fun onSelectAcademicTab(index: Int) = update { studentController.selectAcademicTab(it, index) }
    fun onSelectProfileTab(index: Int) = update { studentController.selectProfileTab(it, index) }
    fun onOpenManualQr() = update { studentController.openManualQrDialog(it) }
    fun onDismissManualQr() = update { studentController.dismissManualQrDialog(it) }
    fun onManualQrCodeChanged(code: String) = update { studentController.updateManualQrCode(it, code) }
    fun onSubmitManualAttendance() = update { studentController.submitManualAttendance(it) }

    // Staff UI actions
    fun onShowClassQr(item: TeachingClassItem) = update {
        it.copy(activeQrClass = item, selectedTab = RoleTab.Scan)
    }
    fun onDismissClassQr() = update { staffController.dismissClassQr(it) }
    fun onToggleClassLock(code: String) = update { staffController.toggleClassLock(it, code) }
    fun onApproveUnitRequest(id: String) = update { staffController.approveUnitRequest(it, id) }
    fun onSetScorecardFilter(filter: ScorecardFilter) = update { staffController.setScorecardFilter(it, filter) }
    fun filteredScorecards(): List<ProgramScorecardItem> = staffController.filteredScorecards(_state.value)
    fun onTriggerFeederSync() {
        update { it.copy(syncStatus = SyncStatus.SYNCING) }
        refreshActiveRole()
    }

    // Server environment
    fun onOpenServerDialog() = update { serverController.openDialog(it) }
    fun onDismissServerDialog() = update { serverController.dismissDialog(it) }
    fun onCustomUrlDraftChanged(url: String) = update { serverController.updateCustomUrlDraft(it, url) }
    fun onSelectServerEnvironment(env: ServerEnvironment) = update { serverController.selectPreset(it, env) }
    fun onApplyCustomServerUrl() = update { serverController.applyCustomUrl(it) }
}
