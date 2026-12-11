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

// ---------------------------------------------------------------------------
// Rust engine bundling.
// `cargo build --release` leaves the native library in audio_engine/target/release.
// We copy it into resources/<os-arch>/ so that both `./gradlew run` and the
// packaged installer (.dmg/.msi/.deb) carry it. At runtime Compose exposes that
// folder as `compose.application.resources.dir`, and JnaAudioEngine adds it to
// the JNA library path.
// ---------------------------------------------------------------------------
val rustReleaseDir = rootProject.projectDir.parentFile.resolve("audio_engine/target/release")
val osName = System.getProperty("os.name").lowercase()
val osArch = System.getProperty("os.arch")

val (resourcesSubdir, nativeLibraryName) = when {
    osName.contains("mac") ->
        (if (osArch == "aarch64") "macos-arm64" else "macos-x64") to "libaudio_engine.dylib"

    osName.contains("win") -> "windows-x64" to "audio_engine.dll"
    else -> "linux-x64" to "libaudio_engine.so"
}

val copyRustLibrary by tasks.registering(Copy::class) {
    description = "Copies the Rust audio engine into the app resources folder."
    from(rustReleaseDir.resolve(nativeLibraryName))
    into(layout.projectDirectory.dir("resources/$resourcesSubdir"))
}

tasks.matching {
    it.name == "run" ||
        it.name.startsWith("prepareAppResources") ||
        it.name.startsWith("package") ||
        it.name.startsWith("createDistributable")
}.configureEach { dependsOn(copyRustLibrary) }

compose.desktop {
    application {
        mainClass = "com.ambientsynth.MainKt"

        jvmArgs += "--enable-native-access=ALL-UNNAMED"

        nativeDistributions {
            targetFormats(TargetFormat.Dmg, TargetFormat.Msi, TargetFormat.Deb)
            packageName = "ProceduralAmbientSynth"
            packageVersion = "1.0.0"
            description = "Procedural ambient sound synthesizer (no audio files)"
            modules("jdk.unsupported")
            appResourcesRootDir.set(layout.projectDirectory.dir("resources"))
        }
    }
}
