# mobile — SIAKA (xsia_xarx) Android App (Jetpack Compose + MVC)

Android mobile implementation of the **SIAKA (`xsia_xarx`)** multi-role portal styled after [`web_app/`](../web_app) and designed in [`mobile_design/design/`](../mobile_design/design) (Dark Mode default `#0A0F1D` / `#0F172A`, live Light/Dark switch, `EN`/`ID` locale switch, `rounded-xs` `4.dp` geometry).

## Architecture: Model–View–Controller (MVC)

```text
app/src/main/java/com/xsiaxarx/mobile/
├── MainActivity.kt               # Wires AppController + stateless Compose Views
├── model/                        # MODEL (pure Kotlin, zero UI imports)
│   ├── DomainModels.kt           # UserRole (5 roles), CourseRecord, TeachingClassItem, etc.
│   ├── AppState.kt               # Single immutable AppUiState + tab/role helpers
│   └── MockDataSource.kt         # Sample academic data (swap with /api/v1 HTTP repo)
├── controller/                   # CONTROLLER (all state transitions & validation)
│   ├── AuthController.kt         # Email/password validation, sign-in, sign-out
│   ├── RoleController.kt         # Multi-role switcher & role-specific bottom nav tabs
│   ├── StudentController.kt      # Academic/profile tabs & manual QR check-in
│   ├── StaffController.kt        # Lecturer QR/lock, Unit approval, Rectorat filter, Admin sync
│   └── AppController.kt          # Facade holding reactive State<AppUiState>
└── view/                         # VIEW (stateless Compose UI reading state + callbacks)
    ├── theme/                    # Color.kt, Type.kt, Theme.kt (LocalDarkTheme, LocalSiakaPalette)
    ├── components/               # RoleColorExt.kt, Components.kt, RoleComponents.kt
    └── screens/                  # Login, RoleSwitcher, StudentDashboard, StudentAcademic,
                                  # QrScan, Profile, Lecturer, UnitLeader, InstitutionLeader, Admin
```

## Interactive Features Implemented
- **Auth Validation** (`AuthController`): checks email format and password length before opening the session.
- **Live Multi-Role Switching** (`RoleController`): tap the circular header avatar (or Search/Menu icon) to jump between `Student (MHS)`, `Lecturer (DSN)`, `Unit Leader (KPS)`, `Institution Leader (RKT)`, and `Administrator (ADM)`.
- **Role-Specific Bottom Navigation** with matching color accents (`Emerald`, `Teal`, `Indigo`, `Amber`, `Violet`).
- **Dark / Light Theme & EN / ID Locale Toggles** on both Login and top app bar.
- **Student Flows**: working `Enrolled / History / Transcript` tabs, `Overview / Biodata / Advisers` profile tabs, and live manual QR check-in dialog.
- **Lecturer Flows**: live `Show QR` modal dialog with session PIN + clickable `OPEN / LOCKED` grade toggle.
- **Unit Leader Flows**: tap pending approvals to approve them live.
- **Institution Leader Flows**: filter the Study Program Scorecard by `All / Ideal / Watch`.
- **Administrator Flows**: tap `ONLINE` / `Feeder Sync` to trigger a live parity refresh.
- **Server Environment Switching (`localDev` / `prod` / Custom URL)**:
  - **Build flavors** (`app/build.gradle.kts`):
    - `localDevDebug`: `http://10.0.2.2:5800/api/v1` (Android emulator -> host `localhost:5800`, allows HTTP for local/LAN testing)
    - `prodRelease` / `prodDebug`: `https://api.siaka.tritunas.ac.id/api/v1` (HTTPS-only network security policy)
  - **Runtime switcher** (`ServerConfig` + `ServerController` + `ServerConfigDialog`): tap the server badge on `LoginScreen` or `Server Endpoint` in `ProfileScreen` to switch between `Local Dev`, `Production`, or a custom LAN URL (e.g., `http://192.168.1.10:5800/api/v1`).

## Build & Run
1. Open `/home/bendo01/Projects/xsia_xarx/mobile` in Android Studio (or install Gradle + JDK 17/21 for CLI builds).
2. `local.properties` points to `/home/bendo01/Android/Sdk` (install SDK Platform 36 or adjust `compileSdk` in `app/build.gradle.kts` to match your installed SDK/AGP).
