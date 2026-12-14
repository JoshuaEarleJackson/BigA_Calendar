plugins {
    id("com.android.application")
}

android {
    namespace = "dev.biga.spike.egui"
    compileSdk = 37
    defaultConfig {
        applicationId = "dev.biga.spike.egui"
        minSdk = 31
        targetSdk = 37
        versionCode = 1
        versionName = "0.0.0"
        ndk { abiFilters += listOf("arm64-v8a") }
    }
    signingConfigs {
        // Persistent debug key from spikes/tools/debug-keystore.sh (cargo-home
        // volume) instead of the per-container ~/.android/debug.keystore.
        // Well-known Android debug defaults, not a secret.
        getByName("debug") {
            storeFile = file(
                System.getenv("BIGA_DEBUG_KEYSTORE") ?: "/cargo-home/android-debug.keystore"
            )
            storePassword = "android"
            keyAlias = "androiddebugkey"
            keyPassword = "android"
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    // Must match the GameActivity version android-activity 0.6 was built for.
    implementation("androidx.games:games-activity:4.4.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
}
