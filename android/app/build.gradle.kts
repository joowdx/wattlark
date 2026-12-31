import groovy.json.JsonSlurper
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

fun textOf(path: String): String =
    providers.fileContents(layout.settingsDirectory.file(path)).asText.get()

/** The rule of 031 data-model "Version", as in Rust and in the app; null when [name] is not a version. */
fun codeOf(name: String): Int? {
    val parts = Regex("(0|[1-9]\\d{0,4})\\.(0|[1-9]\\d?)\\.(0|[1-9]\\d?)").matchEntire(name)?.groupValues?.drop(1) ?: return null
    val (major, minor, patch) = parts.map(String::toInt)
    return (major * 10_000 + minor * 100 + patch).takeIf { it >= 100 }
}

@Suppress("UNCHECKED_CAST")
val examples = JsonSlurper().parseText(textOf("../tests/fixtures/app_versions.json")) as Map<String, List<*>>
examples.getValue("versions").forEach {
    val (name, code) = (it as Map<*, *>).run { get("name") as String to get("code") }
    check(codeOf(name) == code) { "$name is ${codeOf(name)}, not $code" }
}
examples.getValue("no_version").forEach { check(codeOf(it as String) == null) { "\"$it\" is not a version" } }

// The app and the server of one release carry one number. Another one only to try an update (scripts/update-check.sh).
val appVersion: String = providers.gradleProperty("wattlark.version").getOrElse(
    checkNotNull(Regex("(?m)^version = \"(.+)\"$").find(textOf("../Cargo.toml"))) { "Cargo.toml has no version" }.groupValues[1],
)

android {
    namespace = "app.wattlark.attendant"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }

    defaultConfig {
        applicationId = "app.wattlark.attendant"
        minSdk = 26
        targetSdk = 37
        versionCode = checkNotNull(codeOf(appVersion)) { "$appVersion is not a version" }
        versionName = appVersion
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    // The key of the shop's devices is only where a release is made; without it the file stays unsigned.
    val releaseKey = providers.environmentVariable("WATTLARK_KEYSTORE").orNull?.takeIf(String::isNotEmpty)?.let { keystore ->
        signingConfigs.create("release") {
            storeFile = file(keystore)
            storePassword = providers.environmentVariable("WATTLARK_KEYSTORE_PASSWORD").get()
            keyAlias = providers.environmentVariable("WATTLARK_KEY_ALIAS").get()
            keyPassword = providers.environmentVariable("WATTLARK_KEY_PASSWORD").get()
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = releaseKey
            // No device of a shop has an x86 processor, and those parts are half of the file.
            ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a") }
        }
        // For tests on a device and for trying the app: it stands beside the shop's own app and has data of its own.
        create("check") {
            initWith(getByName("debug"))
            applicationIdSuffix = ".check"
            matchingFallbacks += "debug"
        }
    }
    testBuildType = "check"

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        buildConfig = true
        compose = true
    }

    sourceSets {
        // The drawings and colours that the website draws from, so a picture is the same on both.
        getByName("main") { assets.directories.add("../../resources/pictures") }
        getByName("test") {
            // Rules that hold on this computer and on the device alike.
            kotlin.directories.add("src/sharedTest/java")
            resources.directories.add("../../resources/pictures")
            // The rule of the versions, which the server and Gradle follow too.
            resources.directories.add("../../tests/fixtures")
        }
        getByName("androidTest") { kotlin.directories.add("src/sharedTest/java") }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_17
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.navigation.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.datastore.preferences)
    implementation(libs.androidx.work.runtime)
    implementation(libs.androidx.camera.core)
    implementation(libs.androidx.camera.camera2)
    implementation(libs.androidx.camera.lifecycle)
    implementation(libs.androidx.camera.view)
    implementation(libs.mlkit.barcode.scanning)
    implementation(libs.mlkit.text.recognition)
    implementation(libs.zxing.core)
    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.okhttp)
    implementation(libs.retrofit)
    implementation(libs.retrofit.kotlinx.serialization)
    debugImplementation(libs.androidx.compose.ui.tooling)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    "checkImplementation"(libs.androidx.compose.ui.tooling)
    "checkImplementation"(libs.androidx.compose.ui.test.manifest)

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
    testImplementation(libs.okhttp.mockwebserver)
    testImplementation(libs.okhttp.tls)

    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.ext.junit)
    androidTestImplementation(libs.androidx.work.testing)
    androidTestImplementation(libs.kotlinx.coroutines.test)
    androidTestImplementation(libs.okhttp.mockwebserver)
    androidTestImplementation(libs.okhttp.tls)
}
