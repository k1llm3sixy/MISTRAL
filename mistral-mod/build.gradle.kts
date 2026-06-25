import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    kotlin("jvm") version "2.4.0"
    id("net.fabricmc.fabric-loom") version "1.17-SNAPSHOT"
}

version = project.property("mod_version") as String
group = project.property("maven_group") as String

val scijava = providers.gradleProperty("scijava").get()
val fabricKotlin = providers.gradleProperty("fabric_kotlin").get()
val fabricApi = providers.gradleProperty("fabric_api").get()
val mcef = providers.gradleProperty("mcef_26").get()

val nativePath = "../mistral-native"

base {
    archivesName.set(project.property("v261_base_name") as String)
}

val targetJavaVersion = 25
java { toolchain.languageVersion = JavaLanguageVersion.of(targetJavaVersion) }

repositories {
    maven {
        url = uri("https://maven.dimaskama.net/releases")
    }
}

dependencies {
    minecraft("com.mojang:minecraft:26.1")

    api("org.scijava:native-lib-loader:$scijava")
    include("org.scijava:native-lib-loader:$scijava")

    api("net.fabricmc:fabric-loader:0.19.3")
    api("net.fabricmc:fabric-language-kotlin:$fabricKotlin")
    api("net.fabricmc.fabric-api:fabric-api:$fabricApi")
    api("net.dimaskama:mcef-modern:$mcef")

    include("net.fabricmc:fabric-language-kotlin:$fabricKotlin")
}

tasks.processResources {
    val version = providers.gradleProperty("mod_version").get()
    inputs.property("version", version)

    filesMatching("fabric.mod.json") {
        expand("version" to version)
    }

    dependsOn(":copyNativeLibs")
}

tasks.withType<KotlinCompile>().configureEach {
    compilerOptions.jvmTarget.set(JvmTarget.fromTarget(targetJavaVersion.toString()))
}

val buildNativeLinux = tasks.register<Exec>("buildNativeLinux") {
    description = "Сборка нативной библиотеки под линукс"
    workingDir = File(rootDir, nativePath)
    commandLine("cargo", "build", "--release")
}

val buildNativeWindows = tasks.register<Exec>("buildNativeWindows") {
    description = "Сборка нативной библиотеки под винду"
    workingDir = File(rootDir, nativePath)
    commandLine("cargo", "build", "--release", "--target", "x86_64-pc-windows-gnu")
}

val copyNativeLibs = tasks.register<Copy>("copyNativeLibs") {
    description = "Копирование собранных библиотек по папкам"
    dependsOn(buildNativeLinux, buildNativeWindows)

    into(layout.projectDirectory.dir("src/main/resources/natives"))

    into("linux_64") {
        from(File(rootDir, "../mistral-native/target/release/libmistral_native.so"))
    }

    into("windows_64") {
        from(File(rootDir, "../mistral-native/target/x86_64-pc-windows-gnu/release/mistral_native.dll"))
    }
}