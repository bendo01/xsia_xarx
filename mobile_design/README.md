# mobile_design — SIAKA (xsia_xarx) Android (Jetpack Compose)

Multi-role Android mobile UI design (**FigCraft**, Light & Dark Modes) and matching **Jetpack Compose (Material 3)** project styled directly after [`web_app/`](../web_app) (Preline + Tailwind **Emerald `#059669` → Teal `#0D9488`**, **Sky `#0EA5E9`**, **Indigo `#6366F1`**, **Amber `#D97706`**, **Violet `#7C3AED`**, Dark Mode `#0A0F1D` / `#0F172A`, sharp `rounded-xs` `4dp` geometry).

## FigCraft Design Assets (2 Pages, 20 Screens Total)
- Source file: `design/xsia_xarx_mobile.figcraft` (`2,898 nodes`, 2 pages, 10 Light/Dark variables in `web_app Tokens`)
- **Page 1 — Light Mode (`SIAKA Mobile UI (web_app Style)`):**
  - Overview: `design/xsia_xarx_mobile_overview.png`
  - 2× exports: `design/screens/01_login.png` … `10_administrator.png`
- **Page 2 — Dark Mode (`SIAKA Mobile UI (Dark Mode)`):**
  - Overview: `design/xsia_xarx_mobile_dark_overview.png`
  - 2× exports: `design/screens_dark/01_login.png` … `10_administrator.png`
- Screens on each page:
  - Row 1 (Auth & Student): `01 Login`, `02 Dashboard`, `03 Academic`, `04 QR Scan`, `05 Profile`
  - Row 2 (Multi-Role): `06 Role Switcher`, `07 Lecturer`, `08 Unit Leader`, `09 Institution Leader`, `10 Administrator`
- Generation scripts: `design/xsia_xarx_mobile.commands.json`, `design/xsia_xarx_mobile_dark.commands.json`

## Jetpack Compose Project Structure
- **Dark Mode is enabled by default** (`darkTheme = true` in `MainActivity.kt` and `XsiaXarxTheme`); tap the Sun/Moon toggle in `LoginScreen` or `SiakaHeader` to switch live between Dark & Light modes.
- `app/src/main/java/com/xsiaxarx/mobile/ui/theme/` — `Color.kt`, `Type.kt`, `Theme.kt` (`LocalDarkTheme`, `LocalSiakaPalette` for crisp Light/Dark contrast, `CardRadius = 4.dp`)
- `app/src/main/java/com/xsiaxarx/mobile/ui/model/` — `SampleData.kt`, `RoleModels.kt`
- `app/src/main/java/com/xsiaxarx/mobile/ui/components/` — `Components.kt`, `RoleComponents.kt`
- `app/src/main/java/com/xsiaxarx/mobile/ui/screens/` — `LoginScreen`, `DashboardScreen`, `AcademicScreen`, `QrScanScreen`, `ProfileScreen`, `RoleSwitcherScreen`, `LecturerScreen`, `UnitLeaderScreen`, `InstitutionLeaderScreen`, `AdminScreen`

## Open & Build
1. Open `/home/bendo01/Projects/xsia_xarx/mobile_design` in Android Studio (or install Gradle + JDK 17/21 to build from CLI).
2. `local.properties` points to `/home/bendo01/Android/Sdk`. Install Android SDK Platform 36 (or adjust `compileSdk` in `app/build.gradle.kts` to match your installed SDK/AGP).
3. Run `/mcp` in Antigravity CLI to load the configured `figcraft` MCP server.
