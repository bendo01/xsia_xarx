package com.xsiaxarx.mobile.model

/**
 * Single immutable UI state snapshot owned by AppController (Model in MVC).
 * Contains only real server-fetched data — zero dummy/mock defaults.
 */
data class AppUiState(
    // Auth & Session
    val isAuthenticated: Boolean = false,
    val isSubmittingLogin: Boolean = false,
    val emailInput: String = "",
    val passwordInput: String = "",
    val passwordVisible: Boolean = false,
    val authError: String? = null,
    val authToken: String? = null,
    val currentUser: AuthenticatedUser? = null,
    val availableRoles: List<BackendRoleItem> = emptyList(),
    val activeBackendRoleId: String? = null,

    // Shell / Preferences
    val isDarkTheme: Boolean = true,
    val locale: AppLocale = AppLocale.EN,
    val activeRole: UserRole = UserRole.Student,
    val selectedTab: RoleTab = RoleTab.Home,
    val showRoleSwitcher: Boolean = false,
    val showSearchDialog: Boolean = false,
    val searchQuery: String = "",
    val statusMessage: String? = null,
    val isLoadingData: Boolean = false,
    val dataError: String? = null,

    // Server Endpoint (Local Dev / Production / Custom URL)
    val serverConfig: ServerConfig = ServerConfig(),
    val showServerDialog: Boolean = false,
    val customUrlDraft: String = ServerEnvironment.CUSTOM.defaultApiUrl,
    val serverUrlError: String? = null,

    // Student real data
    val studentMetrics: StudentMetrics = StudentMetrics(),
    val studentTrend: List<SemesterPoint> = emptyList(),
    val semesterHistory: List<SemesterHistoryRow> = emptyList(),
    val courses: List<CourseRecord> = emptyList(),
    val advisers: List<AdviserInfo> = emptyList(),
    val academicTabIndex: Int = 0,
    val profileTabIndex: Int = 1,
    val attendanceLogs: List<AttendanceLog> = emptyList(),
    val showManualQrDialog: Boolean = false,
    val manualQrCode: String = "",

    // Lecturer real data
    val lecturerTotals: LecturerTotals = LecturerTotals(),
    val lecturerTrend: List<DualChartPoint> = emptyList(),
    val lecturerTopCourses: List<TopCourseItem> = emptyList(),
    val teachingClasses: List<TeachingClassItem> = emptyList(),
    val activeQrClass: TeachingClassItem? = null,

    // Unit Leader real data
    val unitName: String = "-",
    val unitCode: String = "-",
    val unitHealth: List<ProgressMetric> = emptyList(),
    val unitApprovals: List<UnitApprovalItem> = emptyList(),

    // Institution Leader real data
    val institutionTotals: InstitutionTotals = InstitutionTotals(),
    val rectoratTrend: List<DualChartPoint> = emptyList(),
    val programScorecards: List<ProgramScorecardItem> = emptyList(),
    val scorecardFilter: ScorecardFilter = ScorecardFilter.ALL,

    // Administrator real data
    val adminCounts: AdminCounts = AdminCounts(),
    val feederParity: List<ProgressMetric> = emptyList(),
    val syncStatus: SyncStatus = SyncStatus.ONLINE,
    val systemEvents: List<SystemEventItem> = emptyList()
) {
    val activeBackendRole: BackendRoleItem?
        get() = availableRoles.firstOrNull { it.id == activeBackendRoleId }

    fun tabLabel(tab: RoleTab): String = if (locale == AppLocale.ID) tab.labelId else tab.labelEn
    fun roleTitle(role: UserRole): String = if (locale == AppLocale.ID) role.titleId else role.title
}
