// Android library module for text-processing-rs. Two ways to consume it:
//
//   1. Composite build (primary): a consumer adds this repo (clone or git
//      submodule) and calls `includeBuild("path/to/text-processing-rs/android")`
//      in their settings.gradle.kts. Gradle then builds the Rust .so files +
//      Kotlin bindings itself, via the tasks below, as part of the consumer's
//      own build — same idea as npm/pip installing straight from the git repo.
//      Needs Rust (rustup, cargo-ndk) and an Android NDK on whichever machine
//      runs the build (dev machine or CI); see detectNdk() below for how it's
//      located.
//   2. Maven (`gradle -p android publish`): prebuilt AAR to GitHub Packages —
//      no Rust/NDK needed on the consumer's machine, but requires a PAT and
//      a manual publish step per release.
//
// What lands in the .so — which languages, which parity grammars — comes from
// the `bundle` feature in the workspace Cargo.toml, shared with the other
// three platforms. Nothing about it is configured here; note only that every
// byte is paid once per ABI, so this is the platform where an extra grammar
// costs the most.
//
// Publishing credentials: GITHUB_ACTOR / GITHUB_TOKEN env vars (CI), or
// gpr.user / gpr.key in ~/.gradle/gradle.properties (local; PAT needs
// write:packages).
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.library") version "8.7.3"
    id("org.jetbrains.kotlin.android") version "2.1.0"
    `maven-publish`
}

// Single version source: the workspace Cargo.toml.
val textProcessingVersion: String = rootDir.resolve("../Cargo.toml").readLines()
    .first { it.startsWith("version = ") }
    .substringAfter('"').substringBefore('"')

val crateName = "text_processing_uniffi"
// Forwards to the core's `bundle` feature; see the workspace Cargo.toml.
val cargoFeatures = "bundle"
val libName = "libtext_processing_uniffi"
val hostLibExt = when {
    System.getProperty("os.name").lowercase().contains("mac") -> "dylib"
    System.getProperty("os.name").lowercase().contains("win") -> "dll"
    else -> "so"
}

// "rust-triple" to "jniLibs-abi".
val abis = listOf(
    "aarch64-linux-android" to "arm64-v8a",
    "armv7-linux-androideabi" to "armeabi-v7a",
    "x86_64-linux-android" to "x86_64",
    "i686-linux-android" to "x86",
)

// Checks env vars, then the SDK's ndk/ subdirectory (highest version wins if
// more than one), then Homebrew. Returns null rather than failing so merely
// configuring the project (`gradlew tasks`) works without an NDK installed.
fun findNdk(): String? {
    for (c in listOfNotNull(System.getenv("ANDROID_NDK_HOME"), System.getenv("ANDROID_NDK_ROOT"))) {
        if (file("$c/toolchains/llvm/prebuilt").exists()) return c
    }
    for (base in listOfNotNull(
        System.getenv("ANDROID_HOME"),
        System.getenv("ANDROID_SDK_ROOT"),
        "${System.getProperty("user.home")}/Library/Android/sdk",
    )) {
        val ndkDir = file("$base/ndk")
        val candidate = ndkDir.listFiles()
            ?.filter { file("$it/toolchains/llvm/prebuilt").exists() }
            ?.maxByOrNull { it.name }
        if (candidate != null) return candidate.path
    }
    val brewPrefix = providers.exec {
        commandLine("brew", "--prefix")
        isIgnoreExitValue = true
    }.standardOutput.asText.get().trim()
    if (brewPrefix.isNotEmpty() && file("$brewPrefix/share/android-ndk/toolchains/llvm/prebuilt").exists()) {
        return "$brewPrefix/share/android-ndk"
    }
    return null
}

fun detectNdk(): String = findNdk() ?: throw GradleException(
    "No Android NDK found. Install one (e.g. `brew install --cask android-ndk`) " +
        "or set ANDROID_NDK_HOME."
)

val repoRoot = rootDir.resolve("..")
val targetDir = repoRoot.resolve("target")
val jniLibsDir = layout.buildDirectory.dir("generated/rust/jniLibs")
val kotlinOutDir = layout.buildDirectory.dir("generated/rust/kotlin")

val cargoNdkBuild by tasks.registering(Exec::class) {
    workingDir = repoRoot
    outputs.dir(jniLibsDir)
    doFirst {
        environment("ANDROID_NDK_HOME", detectNdk())
        exec { commandLine(listOf("rustup", "target", "add") + abis.map { it.first }) }
        val ndkArgs = abis.flatMap { (_, abi) -> listOf("-t", abi) }
        commandLine(
            listOf("cargo", "ndk") + ndkArgs +
                listOf(
                    "-o", jniLibsDir.get().asFile.path, "build", "-p", crateName,
                    "--release", "--no-default-features", "--features", cargoFeatures,
                )
        )
    }
    doLast {
        // cargo-ndk copies every .so cargo emitted, and the core crate declares
        // `crate-type = [..., "cdylib"]`, so building the uniffi crate also
        // produces a `libtext_processing_rs.so` nothing loads — ~10 MB of dead
        // weight per ABI in the AAR. Keep only the library JNA opens.
        jniLibsDir.get().asFile.walkTopDown()
            .filter { it.isFile && it.extension == "so" && it.name != "$libName.so" }
            .forEach { it.delete() }

        // Strip what remains: an unstripped Rust cdylib is ~12 MB per ABI
        // against ~1.5 MB stripped, and AGP's own strip step does not reach
        // libraries injected through a jniLibs source dir.
        val strip = file(detectNdk()).resolve("toolchains/llvm/prebuilt")
            .listFiles()?.firstNotNullOfOrNull { host ->
                host.resolve("bin/llvm-strip").takeIf { it.exists() }
            }
        if (strip == null) {
            logger.warn("llvm-strip not found in the NDK; shipping unstripped .so files")
        } else {
            jniLibsDir.get().asFile.walkTopDown()
                .filter { it.isFile && it.extension == "so" }
                .forEach { so -> exec { commandLine(strip.path, so.path) } }
        }
    }
}

val cargoHostBuild by tasks.registering(Exec::class) {
    workingDir = repoRoot
    outputs.file(targetDir.resolve("release/$libName.$hostLibExt"))
    commandLine(
        "cargo", "build", "-p", crateName, "--release",
        "--no-default-features", "--features", cargoFeatures,
    )
}

val uniffiBindgenKotlin by tasks.registering(Exec::class) {
    dependsOn(cargoHostBuild)
    workingDir = repoRoot
    outputs.dir(kotlinOutDir)
    doFirst { mkdir(kotlinOutDir.get()) }
    commandLine(
        "cargo", "run", "-q", "-p", crateName, "--bin", "uniffi-bindgen", "--",
        "generate", "--library", targetDir.resolve("release/$libName.$hostLibExt").path,
        "--language", "kotlin", "--out-dir", kotlinOutDir.get().asFile.path,
    )
}

android {
    // AGP requires a dotted namespace; only used for the (empty) R class.
    namespace = "textprocessing.android"
    compileSdk = 35

    // Point AGP at the same NDK the Rust build uses, so it can strip the .so
    // files it packages. Without this it logs "Unable to strip the following
    // libraries" and ships them with symbols and debug line tables intact —
    // several times larger than needed (the release profile carries
    // `debug = 1`; see the workspace Cargo.toml for why).
    findNdk()?.let { ndkPath = it }

    defaultConfig {
        minSdk = 21
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets["main"].apply {
        java.srcDir(kotlinOutDir)
        jniLibs.srcDir(jniLibsDir)
    }

    publishing {
        singleVariant("release")
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

dependencies {
    // UniFFI-generated Kotlin loads the .so through JNA.
    implementation("net.java.dev.jna:jna:5.15.0@aar")
}

// preBuild is AGP's standard pre-variant barrier task — every compile/package
// task for every variant depends on it, so this is enough to guarantee the
// Rust build runs before anything tries to use its output.
tasks.named("preBuild") {
    dependsOn(cargoNdkBuild, uniffiBindgenKotlin)
}

publishing {
    publications {
        register<MavenPublication>("release") {
            // Deliberately terse coordinates:
            // implementation("textprocessing:textprocessing:x.y.z")
            groupId = "textprocessing"
            artifactId = "textprocessing"
            version = textProcessingVersion
            afterEvaluate { from(components["release"]) }
        }
    }
    repositories {
        maven {
            name = "GitHubPackages"
            url = uri("https://maven.pkg.github.com/thuongvovan/text-processing-rs")
            credentials {
                username = System.getenv("GITHUB_ACTOR") ?: providers.gradleProperty("gpr.user").orNull
                password = System.getenv("GITHUB_TOKEN") ?: providers.gradleProperty("gpr.key").orNull
            }
        }
    }
}
