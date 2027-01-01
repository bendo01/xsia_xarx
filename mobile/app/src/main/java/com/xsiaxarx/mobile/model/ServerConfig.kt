package com.xsiaxarx.mobile.model

/**
 * Target backend server configuration (pure Kotlin Model — zero UI imports).
 * URLs match client/.env.dev.example and client/.env.production.example.
 */
enum class ServerEnvironment(
    val label: String,
    val shortLabel: String,
    val defaultApiUrl: String,
    val defaultWsUrl: String
) {
    LOCAL_DEV(
        label = "Local Dev Server",
        shortLabel = "LOCAL DEV",
        defaultApiUrl = "http://10.0.2.2:5800/api/v1",
        defaultWsUrl = "ws://10.0.2.2:5800/api/v1/realtime/ws"
    ),
    PRODUCTION(
        label = "Production Server",
        shortLabel = "PRODUCTION",
        defaultApiUrl = "https://api.siaka.tritunas.ac.id/api/v1",
        defaultWsUrl = "wss://api.siaka.tritunas.ac.id/api/v1/realtime/ws"
    ),
    CUSTOM(
        label = "Custom URL (LAN / Staging)",
        shortLabel = "CUSTOM",
        defaultApiUrl = "http://192.168.1.10:5800/api/v1",
        defaultWsUrl = "ws://192.168.1.10:5800/api/v1/realtime/ws"
    );

    companion object {
        fun fromBuildConfig(envName: String): ServerEnvironment =
            if (envName == "LOCAL_DEV") LOCAL_DEV else PRODUCTION
    }
}

data class ServerConfig(
    val environment: ServerEnvironment = ServerEnvironment.LOCAL_DEV,
    val apiBaseUrl: String = ServerEnvironment.LOCAL_DEV.defaultApiUrl,
    val wsBaseUrl: String = ServerEnvironment.LOCAL_DEV.defaultWsUrl
) {
    /** Compact display label such as "10.0.2.2:5800" or "api.siaka.tritunas.ac.id". */
    val hostSummary: String
        get() = apiBaseUrl
            .removePrefix("https://")
            .removePrefix("http://")
            .substringBefore("/")
}
