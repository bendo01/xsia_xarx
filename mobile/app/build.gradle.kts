plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "com.xsiaxarx.mobile"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.xsiaxarx.mobile"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "1.0.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
        resValues = true
    }

    flavorDimensions += "environment"
    productFlavors {
        create("localDev") {
            dimension = "environment"
            applicationIdSuffix = ".dev"
            versionNameSuffix = "-dev"
            buildConfigField("String", "ENV_NAME", "\"LOCAL_DEV\"")
            buildConfigField("String", "API_BASE_URL", "\"http://10.0.2.2:5800/api/v1\"")
            buildConfigField("String", "WS_BASE_URL", "\"ws://10.0.2.2:5800/api/v1/realtime/ws\"")
            resValue("string", "app_name", "SIAKA Dev")
        }
        create("prod") {
            dimension = "environment"
            buildConfigField("String", "ENV_NAME", "\"PRODUCTION\"")
            buildConfigField("String", "API_BASE_URL", "\"https://api.siaka.tritunas.ac.id/api/v1\"")
            buildConfigField("String", "WS_BASE_URL", "\"wss://api.siaka.tritunas.ac.id/api/v1/realtime/ws\"")
            resValue("string", "app_name", "SIAKA")
        }
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.activity.compose)

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons.extended)

    debugImplementation(libs.androidx.compose.ui.tooling)
}
