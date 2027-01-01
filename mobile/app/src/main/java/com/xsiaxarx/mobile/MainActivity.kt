package com.xsiaxarx.mobile

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import com.xsiaxarx.mobile.controller.AppController
import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.RoleTab
import com.xsiaxarx.mobile.model.ServerConfig
import com.xsiaxarx.mobile.model.ServerEnvironment
import com.xsiaxarx.mobile.model.UserRole
import com.xsiaxarx.mobile.view.components.CommandSearchDialog
import com.xsiaxarx.mobile.view.components.RoleBottomBar
import com.xsiaxarx.mobile.view.components.ServerConfigDialog
import com.xsiaxarx.mobile.view.components.SiakaHeader
import com.xsiaxarx.mobile.view.screens.AdminScreen
import com.xsiaxarx.mobile.view.screens.InstitutionLeaderScreen
import com.xsiaxarx.mobile.view.screens.LecturerScreen
import com.xsiaxarx.mobile.view.screens.LoginScreen
import com.xsiaxarx.mobile.view.screens.ProfileScreen
import com.xsiaxarx.mobile.view.screens.QrScanScreen
import com.xsiaxarx.mobile.view.screens.RoleSwitcherScreen
import com.xsiaxarx.mobile.view.screens.StudentAcademicScreen
import com.xsiaxarx.mobile.view.screens.StudentDashboardScreen
import com.xsiaxarx.mobile.view.screens.UnitLeaderScreen
import com.xsiaxarx.mobile.view.theme.EmeraldPrimary
import com.xsiaxarx.mobile.view.theme.LocalSiakaPalette
import com.xsiaxarx.mobile.view.theme.XsiaXarxTheme

/**
 * Entry point connecting the MVC layers:
 * - Model: AppUiState / DomainModels / MockDataSource (model/)
 * - Controller: AppController + sub-controllers (controller/)
 * - View: Stateless Jetpack Compose screens & components (view/)
 */
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val controller = remember {
                val env = ServerEnvironment.fromBuildConfig(BuildConfig.ENV_NAME)
                val initial = AppUiState(
                    serverConfig = ServerConfig(
                        environment = env,
                        apiBaseUrl = BuildConfig.API_BASE_URL,
                        wsBaseUrl = BuildConfig.WS_BASE_URL
                    )
                )
                AppController(initialState = initial)
            }
            val state by controller.state
            XsiaXarxTheme(darkTheme = state.isDarkTheme) {
                SiakaMvcApp(controller = controller)
            }
        }
    }
}

@Composable
fun SiakaMvcApp(controller: AppController) {
    val state by controller.state
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(state.statusMessage) {
        state.statusMessage?.let { msg ->
            snackbarHostState.showSnackbar(msg)
            controller.clearStatusMessage()
        }
    }

    if (state.showSearchDialog) {
        CommandSearchDialog(
            query = state.searchQuery,
            onQueryChange = controller::updateSearchQuery,
            onSelectRole = controller::onSwitchRole,
            onDismiss = controller::dismissSearch
        )
    }

    if (state.showServerDialog) {
        ServerConfigDialog(
            current = state.serverConfig,
            customDraft = state.customUrlDraft,
            errorText = state.serverUrlError,
            onSelectPreset = controller::onSelectServerEnvironment,
            onCustomDraftChange = controller::onCustomUrlDraftChanged,
            onApplyCustom = controller::onApplyCustomServerUrl,
            onDismiss = controller::onDismissServerDialog
        )
    }

    if (!state.isAuthenticated) {
        Scaffold(
            modifier = Modifier.fillMaxSize(),
            snackbarHost = { SnackbarHost(snackbarHostState) }
        ) { innerPadding ->
            LoginScreen(
                state = state,
                onEmailChanged = controller::onEmailChanged,
                onPasswordChanged = controller::onPasswordChanged,
                onTogglePasswordVisibility = controller::onTogglePasswordVisibility,
                onSignIn = controller::onSignIn,
                onToggleTheme = controller::toggleTheme,
                onToggleLocale = controller::toggleLocale,
                onOpenServerConfig = controller::onOpenServerDialog,
                modifier = Modifier.padding(innerPadding)
            )
        }
    } else {
        Scaffold(
            modifier = Modifier.fillMaxSize(),
            snackbarHost = { SnackbarHost(snackbarHostState) },
            topBar = {
                Column {
                    SiakaHeader(
                        role = state.activeRole,
                        userInitials = state.currentUser?.initials ?: state.activeRole.initials,
                        localeLabel = state.locale.code,
                        onOpenSearch = controller::openSearch,
                        onToggleTheme = controller::toggleTheme,
                        onToggleLocale = controller::toggleLocale,
                        onOpenRoleSwitcher = controller::onOpenRoleSwitcher
                    )
                    if (state.isLoadingData) {
                        LinearProgressIndicator(
                            modifier = Modifier.fillMaxWidth(),
                            color = EmeraldPrimary
                        )
                    }
                    state.dataError?.let { err ->
                        val p = LocalSiakaPalette.current
                        Surface(modifier = Modifier.fillMaxWidth(), color = p.dangerSoft) {
                            Text(err, color = p.dangerText, fontSize = 11.sp, modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp))
                        }
                    }
                }
            },
            bottomBar = {
                if (!state.showRoleSwitcher) {
                    RoleBottomBar(
                        role = state.activeRole,
                        tabs = controller.tabsForActiveRole(),
                        selectedTab = state.selectedTab,
                        labelOf = { tab ->
                            if (state.activeRole == UserRole.Lecturer && tab == RoleTab.Scan) {
                                if (state.locale.code == "ID") "Tampil QR" else "Show QR"
                            } else {
                                state.tabLabel(tab)
                            }
                        },
                        onSelectTab = controller::onSelectTab
                    )
                }
            }
        ) { innerPadding ->
            Box(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
                if (state.showRoleSwitcher) {
                    RoleSwitcherScreen(
                        state = state,
                        onSelectBackendRole = controller::onSwitchBackendRole,
                        onDismiss = controller::onCloseRoleSwitcher
                    )
                } else if (state.selectedTab == RoleTab.Profile) {
                    ProfileScreen(
                        state = state,
                        onSelectProfileTab = controller::onSelectProfileTab,
                        onOpenRoleSwitcher = controller::onOpenRoleSwitcher,
                        onToggleTheme = controller::toggleTheme,
                        onToggleLocale = controller::toggleLocale,
                        onOpenServerConfig = controller::onOpenServerDialog,
                        onSignOut = controller::onSignOut
                    )
                } else {
                    when (state.activeRole) {
                        UserRole.Student -> when (state.selectedTab) {
                            RoleTab.Academic -> StudentAcademicScreen(
                                state = state,
                                onSelectTab = controller::onSelectAcademicTab
                            )
                            RoleTab.Scan -> QrScanScreen(
                                state = state,
                                onOpenManualDialog = controller::onOpenManualQr,
                                onDismissManualDialog = controller::onDismissManualQr,
                                onManualCodeChange = controller::onManualQrCodeChanged,
                                onSubmitManual = controller::onSubmitManualAttendance
                            )
                            else -> StudentDashboardScreen(
                                state = state,
                                onNavigateTab = controller::onSelectTab
                            )
                        }
                        UserRole.Lecturer -> LecturerScreen(
                            state = state,
                            onShowQr = controller::onShowClassQr,
                            onSelectTab = controller::onSelectTab
                        )
                        UserRole.UnitLeader -> UnitLeaderScreen(
                            state = state,
                            onApproveRequest = controller::onApproveUnitRequest
                        )
                        UserRole.InstitutionLeader -> InstitutionLeaderScreen(
                            state = state,
                            filteredScorecards = controller.filteredScorecards(),
                            onSelectFilter = controller::onSetScorecardFilter
                        )
                        UserRole.Administrator -> AdminScreen(
                            state = state,
                            onRunSync = controller::onTriggerFeederSync
                        )
                    }
                }
            }
        }
    }
}
