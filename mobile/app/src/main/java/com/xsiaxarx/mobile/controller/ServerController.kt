package com.xsiaxarx.mobile.controller

import com.xsiaxarx.mobile.model.AppUiState
import com.xsiaxarx.mobile.model.ServerConfig
import com.xsiaxarx.mobile.model.ServerEnvironment

/**
 * Manages switching between Local Dev, Production, and Custom server URLs (MVC Controller).
 */
class ServerController {
    fun openDialog(state: AppUiState): AppUiState =
        state.copy(
            showServerDialog = true,
            serverUrlError = null,
            customUrlDraft = if (state.serverConfig.environment == ServerEnvironment.CUSTOM) {
                state.serverConfig.apiBaseUrl
            } else {
                state.customUrlDraft
            }
        )

    fun dismissDialog(state: AppUiState): AppUiState =
        state.copy(showServerDialog = false, serverUrlError = null)

    fun updateCustomUrlDraft(state: AppUiState, value: String): AppUiState =
        state.copy(customUrlDraft = value, serverUrlError = null)

    fun selectPreset(state: AppUiState, env: ServerEnvironment): AppUiState {
        if (env == ServerEnvironment.CUSTOM) {
            return applyCustomUrl(state)
        }
        val config = ServerConfig(
            environment = env,
            apiBaseUrl = env.defaultApiUrl,
            wsBaseUrl = env.defaultWsUrl
        )
        return state.copy(
            serverConfig = config,
            showServerDialog = false,
            serverUrlError = null,
            statusMessage = "Server set to ${env.shortLabel} (${config.hostSummary})"
        )
    }

    fun applyCustomUrl(state: AppUiState): AppUiState {
        val raw = state.customUrlDraft.trim().trimEnd('/')
        if (!raw.startsWith("http://") && !raw.startsWith("https://")) {
            return state.copy(serverUrlError = "URL must start with http:// or https://")
        }
        val hostPart = raw.removePrefix("https://").removePrefix("http://")
        if (hostPart.isBlank() || hostPart.contains(" ")) {
            return state.copy(serverUrlError = "Enter a valid host, e.g. http://192.168.1.10:5800/api/v1")
        }
        val apiUrl = if (raw.endsWith("/api/v1")) raw else "$raw/api/v1"
        val wsUrl = apiUrl
            .replaceFirst("https://", "wss://")
            .replaceFirst("http://", "ws://") + "/realtime/ws"
        val config = ServerConfig(
            environment = ServerEnvironment.CUSTOM,
            apiBaseUrl = apiUrl,
            wsBaseUrl = wsUrl
        )
        return state.copy(
            serverConfig = config,
            customUrlDraft = apiUrl,
            showServerDialog = false,
            serverUrlError = null,
            statusMessage = "Server set to CUSTOM (${config.hostSummary})"
        )
    }
}
