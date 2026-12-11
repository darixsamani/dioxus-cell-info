// Android side of `dioxus-cell-info`: permissions in the manifest + the Kotlin
// that reads the telephony stack. `dx` copies this directory into the app's
// Gradle project (see `#[manganis::ffi("android")]` in src/lib.rs) and builds it
// as a library module. No plugin versions here: the app's root project supplies them.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "dev.dioxus.cellinfo"
    compileSdk = 34

    defaultConfig {
        minSdk = 24
        // Keeps the entry points Rust reaches through JNI alive in R8.
        consumerProguardFiles("consumer-rules.pro")
    }

    buildFeatures {
        buildConfig = false
        resValues = false
        shaders = false
    }

    // Kotlin refuses to build when its JVM target differs from Java's.
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    kotlinOptions {
        jvmTarget = "1.8"
    }
}

// Only framework APIs (android.telephony, android.location, org.json).
dependencies {}
