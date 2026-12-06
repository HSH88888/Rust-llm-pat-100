plugins {
    id("com.android.application")
}

android {
    namespace = "com.hsh88888.rustpet"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.hsh88888.rustpet"
        minSdk = 26
        targetSdk = 36
        versionCode = 6
        versionName = "1.3.0"
        // 순수 러스트 두뇌는 arm64-v8a JNI .so 로 들어간다.
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    sourceSets["main"].jniLibs.srcDirs("src/main/jniLibs")

    signingConfigs {
        getByName("debug") {
            storeFile = file(System.getProperty("user.home") + "/.android/debug.keystore")
        }
    }

    buildTypes {
        release {
            // 약 1MB 대로 줄이기 위해 R8 + 리소스 축소. 디버그 키로 서명해 바로 설치되게 한다.
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = signingConfigs.getByName("debug")
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }

    buildFeatures {
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    testOptions {
        unitTests {
            isReturnDefaultValues = true
            all { it.testLogging { events("passed", "failed", "skipped") } }
        }
    }

    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }

    packaging {
        resources.excludes += "/META-INF/{AL2.0,LGPL2.1}"
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
}

// AGP 9 는 Kotlin 지원을 기본으로 끼워 넣는다. 이 앱은 표준 Java View 만 쓰므로
// kotlin-stdlib 을 빼서 dex 를 줄인다(APK 슬림).
configurations.configureEach {
    exclude(group = "org.jetbrains.kotlin", module = "kotlin-stdlib")
    exclude(group = "org.jetbrains.kotlin", module = "kotlin-stdlib-jdk8")
    exclude(group = "org.jetbrains.kotlin", module = "kotlin-stdlib-jdk7")
}
