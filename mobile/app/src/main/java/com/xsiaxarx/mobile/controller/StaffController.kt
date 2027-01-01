package com.xsiaxarx.mobile.controller

import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.ApprovalStatus
import com.xsiaxarx.mobile.model.ProgramScorecardItem
import com.xsiaxarx.mobile.model.ScorecardFilter
import com.xsiaxarx.mobile.model.SyncStatus
import com.xsiaxarx.mobile.model.TeachingClassItem

/** Manages Lecturer, Unit Leader, Institution Leader, and Administrator actions (MVC Controller). */
class StaffController {
    // Lecturer
    fun showClassQr(state: AppUiState, item: TeachingClassItem): AppUiState =
        state.copy(activeQrClass = item)

    fun dismissClassQr(state: AppUiState): AppUiState =
        state.copy(activeQrClass = null)

    fun toggleClassLock(state: AppUiState, code: String): AppUiState {
        val updated = state.teachingClasses.map {
            if (it.code == code) it.copy(locked = !it.locked) else it
        }
        val target = updated.firstOrNull { it.code == code }
        val verb = if (target?.locked == true) "locked" else "reopened"
        return state.copy(
            teachingClasses = updated,
            statusMessage = "$code grades $verb."
        )
    }

    // Unit Leader
    fun approveUnitRequest(state: AppUiState, id: String): AppUiState {
        val updated = state.unitApprovals.map { item ->
            if (item.id == id && item.status != ApprovalStatus.APPROVED) {
                item.copy(status = ApprovalStatus.APPROVED, tag = "APPROVED")
            } else {
                item
            }
        }
        return state.copy(
            unitApprovals = updated,
            statusMessage = "Approval status updated."
        )
    }

    // Institution Leader
    fun setScorecardFilter(state: AppUiState, filter: ScorecardFilter): AppUiState =
        state.copy(scorecardFilter = filter)

    fun filteredScorecards(state: AppUiState): List<ProgramScorecardItem> = when (state.scorecardFilter) {
        ScorecardFilter.ALL -> state.programScorecards
        ScorecardFilter.IDEAL -> state.programScorecards.filter { it.ideal }
        ScorecardFilter.WATCH -> state.programScorecards.filter { !it.ideal }
    }

    // Administrator
    fun triggerFeederSync(state: AppUiState): AppUiState {
        val updatedParity = state.feederParity.map { metric ->
            when {
                metric.label.startsWith("Students") -> metric.copy(fraction = 1f, percentText = "100.0%")
                metric.label.startsWith("Semester") -> metric.copy(fraction = 0.991f, percentText = "99.1%")
                else -> metric
            }
        }
        return state.copy(
            syncStatus = SyncStatus.SYNCED,
            feederParity = updatedParity,
            statusMessage = "PDDikti Feeder parity refreshed."
        )
    }
}
