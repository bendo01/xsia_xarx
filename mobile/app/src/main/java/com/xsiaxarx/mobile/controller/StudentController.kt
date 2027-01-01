package com.xsiaxarx.mobile.controller

import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.AttendanceLog
import com.xsiaxarx.mobile.model.AttendanceStatus

/** Manages Student flows: academic tabs, profile tabs, and QR manual check-in (MVC Controller). */
class StudentController {
    fun selectAcademicTab(state: AppUiState, index: Int): AppUiState =
        state.copy(academicTabIndex = index.coerceIn(0, 2))

    fun selectProfileTab(state: AppUiState, index: Int): AppUiState =
        state.copy(profileTabIndex = index.coerceIn(0, 2))

    fun openManualQrDialog(state: AppUiState): AppUiState =
        state.copy(showManualQrDialog = true, manualQrCode = "")

    fun dismissManualQrDialog(state: AppUiState): AppUiState =
        state.copy(showManualQrDialog = false, manualQrCode = "")

    fun updateManualQrCode(state: AppUiState, code: String): AppUiState =
        state.copy(manualQrCode = code.take(12))

    fun submitManualAttendance(state: AppUiState): AppUiState {
        val code = state.manualQrCode.trim().uppercase()
        if (code.length < 4) {
            return state.copy(statusMessage = "Enter at least 4 characters for the session token.")
        }
        val entry = AttendanceLog(
            id = "checkin-${state.attendanceLogs.size + 1}",
            code = "INF-301",
            title = "Distributed Systems (PIN $code)",
            timestamp = "Just now",
            status = AttendanceStatus.PRESENT
        )
        return state.copy(
            attendanceLogs = listOf(entry) + state.attendanceLogs,
            showManualQrDialog = false,
            manualQrCode = "",
            statusMessage = "Attendance recorded for INF-301 ($code)."
        )
    }
}
