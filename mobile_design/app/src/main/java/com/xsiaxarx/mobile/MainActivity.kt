package com.xsiaxarx.mobile

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import com.xsiaxarx.mobile.ui.components.SiakaBottomBar
import com.xsiaxarx.mobile.ui.components.SiakaHeader
import com.xsiaxarx.mobile.ui.model.AppTab
import com.xsiaxarx.mobile.ui.model.UserRole
import com.xsiaxarx.mobile.ui.screens.AcademicScreen
import com.xsiaxarx.mobile.ui.screens.AdminScreen
import com.xsiaxarx.mobile.ui.screens.DashboardScreen
import com.xsiaxarx.mobile.ui.screens.InstitutionLeaderScreen
import com.xsiaxarx.mobile.ui.screens.LecturerScreen
import com.xsiaxarx.mobile.ui.screens.LoginScreen
import com.xsiaxarx.mobile.ui.screens.ProfileScreen
import com.xsiaxarx.mobile.ui.screens.QrScanScreen
import com.xsiaxarx.mobile.ui.screens.RoleSwitcherScreen
import com.xsiaxarx.mobile.ui.screens.UnitLeaderScreen
import com.xsiaxarx.mobile.ui.theme.XsiaXarxTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            var darkTheme by remember { mutableStateOf(true) }
            XsiaXarxTheme(darkTheme = darkTheme) {
                SiakaMobileApp(
                    onToggleTheme = { darkTheme = !darkTheme }
                )
            }
        }
    }
}

@Composable
fun SiakaMobileApp(
    onToggleTheme: () -> Unit = {}
) {
    var isAuthenticated by remember { mutableStateOf(false) }
    var activeRole by remember { mutableStateOf(UserRole.Student) }
    var showRoleSwitcher by remember { mutableStateOf(false) }
    var selectedTab by remember { mutableStateOf(AppTab.Home) }
    var locale by remember { mutableStateOf("EN") }

    if (!isAuthenticated) {
        Scaffold(modifier = Modifier.fillMaxSize()) { innerPadding ->
            LoginScreen(
                onSignInSuccess = {
                    activeRole = UserRole.Student
                    selectedTab = AppTab.Home
                    showRoleSwitcher = false
                    isAuthenticated = true
                },
                onToggleTheme = onToggleTheme,
                modifier = Modifier.padding(innerPadding)
            )
        }
    } else {
        Scaffold(
            modifier = Modifier.fillMaxSize(),
            topBar = {
                SiakaHeader(
                    initials = activeRole.initials,
                    avatarColor = activeRole.accent,
                    onSwitchRole = { showRoleSwitcher = !showRoleSwitcher },
                    onToggleTheme = onToggleTheme,
                    onToggleLocale = { locale = if (locale == "EN") "ID" else "EN" },
                    localeLabel = locale
                )
            },
            bottomBar = {
                if (!showRoleSwitcher && activeRole == UserRole.Student) {
                    SiakaBottomBar(
                        selectedTab = selectedTab,
                        onSelectTab = { selectedTab = it }
                    )
                }
            }
        ) { innerPadding ->
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
            ) {
                if (showRoleSwitcher) {
                    RoleSwitcherScreen(
                        currentRole = activeRole,
                        onSelectRole = { role ->
                            activeRole = role
                            selectedTab = AppTab.Home
                            showRoleSwitcher = false
                        },
                        onDismiss = { showRoleSwitcher = false }
                    )
                } else {
                    when (activeRole) {
                        UserRole.Student -> when (selectedTab) {
                            AppTab.Home -> DashboardScreen(
                                onOpenAcademic = { selectedTab = AppTab.Academic },
                                onOpenScan = { selectedTab = AppTab.Scan },
                                onOpenProfile = { selectedTab = AppTab.Profile }
                            )
                            AppTab.Academic -> AcademicScreen()
                            AppTab.Scan -> QrScanScreen()
                            AppTab.Profile -> ProfileScreen(
                                onSignOut = { isAuthenticated = false },
                                onToggleTheme = onToggleTheme
                            )
                        }
                        UserRole.Lecturer -> LecturerScreen()
                        UserRole.UnitLeader -> UnitLeaderScreen()
                        UserRole.InstitutionLeader -> InstitutionLeaderScreen()
                        UserRole.Administrator -> AdminScreen()
                    }
                }
            }
        }
    }
}
