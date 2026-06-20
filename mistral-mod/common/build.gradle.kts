plugins {
    kotlin("jvm") version "2.4.0"
}

repositories {
    mavenCentral()
}

val targetJavaVersion = 21
java {
    toolchain.languageVersion = JavaLanguageVersion.of(targetJavaVersion)
}

dependencies {
    implementation("org.scijava:native-lib-loader:2.5.0")

    val lwjglVersion = "3.3.3"
    implementation("org.lwjgl:lwjgl:$lwjglVersion")
    implementation("org.lwjgl:lwjgl-tinyfd:$lwjglVersion")
}

tasks.processResources {
    dependsOn(rootProject.tasks.named("copyNativeLibs"))
}

tasks.withType<JavaCompile>().configureEach {
    options.encoding = "UTF-8"
    options.release.set(targetJavaVersion)
}

tasks.withType<org.jetbrains.kotlin.gradle.tasks.KotlinCompile>().configureEach {
    compilerOptions.jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.fromTarget(targetJavaVersion.toString()))
}