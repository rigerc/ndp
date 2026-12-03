import groovy.json.JsonSlurper

plugins {
    id("com.android.application")
    id("dev.flutter.flutter-gradle-plugin")
}

val projectConfig = JsonSlurper().parse(rootProject.file("../../project.json")) as Map<*, *>
val signing = listOf(
    "ANDROID_KEYSTORE_PATH",
    "ANDROID_KEYSTORE_PASSWORD",
    "ANDROID_KEY_ALIAS",
    "ANDROID_KEY_PASSWORD",
).associateWith { providers.environmentVariable(it).orNull?.takeIf(String::isNotBlank) }
val hasSigning = signing.values.all { it != null }
require(hasSigning || signing.values.all { it == null }) {
    "Set all four Android signing environment variables together."
}

android {
    namespace = "nl.bsgb.ndp"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = projectConfig["applicationId"] as String
        manifestPlaceholders["appDisplayName"] = projectConfig["name"] as String
        minSdk = 29
        targetSdk = flutter.targetSdkVersion
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    signingConfigs {
        if (hasSigning) {
            create("release") {
                storeFile = file(requireNotNull(signing["ANDROID_KEYSTORE_PATH"]))
                storePassword = signing["ANDROID_KEYSTORE_PASSWORD"]
                keyAlias = signing["ANDROID_KEY_ALIAS"]
                keyPassword = signing["ANDROID_KEY_PASSWORD"]
            }
        }
    }

    buildTypes {
        release {
            if (hasSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
