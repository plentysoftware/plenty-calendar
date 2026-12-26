import java.util.Properties

plugins { id("com.android.application") }

// the version, as 0.20.4 kept it: raising VERSION_NAME on main makes a release (.github/workflows/release.yml)
val props = Properties().apply { file("../../gradle.properties").inputStream().use { load(it) } }

android {
    namespace = "org.plentysoftware.calendar"
    compileSdk = 36
    defaultConfig {
        // the same app ID as 0.20.4, so the update keeps everything (Plenty Core guide §17)
        applicationId = "org.plentysoftware.calendar"
        minSdk = 26
        targetSdk = 36
        versionCode = props.getProperty("VERSION_CODE").toInt()
        versionName = props.getProperty("VERSION_NAME")
    }
    sourceSets["main"].jniLibs.directories.add("../../crates/app/jniLibs")
    // releases are built unsigned, and signed afterwards in the release's own sign job (.github/workflows/release.yml:
    // the Plenty Apps key only ever in that job and the plenty-release environment)
    signingConfigs {
        // debug builds (GitHub's and any computer's) signed with one key kept here (the same as Plenty Talk's), so each
        // new debug build installs over the last on the test phone (each GitHub runner made its own key, and Android
        // refused the update). A debug key is no secret: it signs only the .debug apps, never a release
        getByName("debug") {
            storeFile = file("debug.keystore")
            storePassword = "android"
            keyAlias = "androiddebugkey"
            keyPassword = "android"
        }
    }
    packaging { jniLibs { useLegacyPackaging = false } }
    // one APK per phone processor (Declan, 14 December 2026): about a third the size of one APK carrying all three
    splits {
        abi {
            isEnable = true
            reset()
            include("armeabi-v7a", "x86_64", "arm64-v8a")
            isUniversalApk = false
        }
    }
    buildTypes {
        // built here to check on the phone: its own ID beside the real app, signed with this computer's key
        debug {
            applicationIdSuffix = ".debug"
        }
        // releases are built unsigned here, and signed in the release's own sign job
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            // plenty-shell's classes are reached from Rust by name; the app's stubs keep 0.20.4's names
            proguardFiles("proguard-rules.pro")
        }
    }
}

dependencies { implementation(project(":shell")) }

// Each processor's APK gets its own version code: VERSION_CODE × 10, plus 1 (armeabi-v7a, old 32-bit phones),
// 2 (x86_64, emulators and a few tablets) or 3 (arm64-v8a, nearly every phone). arm64 is highest, so F-Droid gives an
// arm64 phone the arm64 APK; every code (261, 262, 263) is above 0.20.4's 25, so phones that have it update.
val abiCodes = mapOf("armeabi-v7a" to 1, "x86_64" to 2, "arm64-v8a" to 3)
androidComponents {
    onVariants { variant ->
        variant.outputs.forEach { output ->
            val abi = output.filters
                .find { it.filterType == com.android.build.api.variant.FilterConfiguration.FilterType.ABI }
                ?.identifier
            val extra = abiCodes[abi] ?: return@forEach
            output.versionCode.set(props.getProperty("VERSION_CODE").toInt() * 10 + extra)
        }
    }
}
