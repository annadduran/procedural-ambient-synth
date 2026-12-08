import org.jetbrains.compose.desktop.application.dsl.TargetFormat

plugins {
    alias(libs.plugins.kotlinJvm)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
}

dependencies {
    implementation(project(":shared"))

    implementation(libs.compose.ui)
    implementation(libs.kotlinx.coroutinesSwing)

    implementation(libs.compose.uiToolingPreview)
}

compose.desktop {
    application {
        mainClass = "com.ambientsynth.MainKt"

        // Folder where `cargo build --release` leaves libaudio_engine.dylib/.so/.dll
        val rustLibraryDir = rootProject.projectDir.parentFile.resolve("audio_engine/target/release")
        jvmArgs += listOf(
            "-Djna.library.path=${rustLibraryDir.absolutePath}",
            "--enable-native-access=ALL-UNNAMED",
        )

        nativeDistributions {
            targetFormats(TargetFormat.Dmg, TargetFormat.Msi, TargetFormat.Deb)
            packageName = "com.ambientsynth"
            packageVersion = "1.0.0"
        }
    }
}
