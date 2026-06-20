import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    kotlin("jvm") version "2.4.0"
    id("net.fabricmc.fabric-loom") version "1.17-SNAPSHOT"
}

version = project.property("mod_version") as String
group = project.property("maven_group") as String

base {
    archivesName.set(project.property("v261_base_name") as String)
}

val targetJavaVersion = 25
java { toolchain.languageVersion = JavaLanguageVersion.of(targetJavaVersion) }

sourceSets {
    main {
        kotlin.srcDir("../common/src/main/kotlin")
        resources.srcDir("../common/src/main/resources")
    }
}

dependencies {
    minecraft("com.mojang:minecraft:26.1")

    api("org.scijava:native-lib-loader:2.5.0")
    include("org.scijava:native-lib-loader:2.5.0")

    api("net.fabricmc:fabric-loader:0.19.3")
    api("net.fabricmc:fabric-language-kotlin:1.13.12+kotlin.2.4.0")
    api("net.fabricmc.fabric-api:fabric-api:0.145.1+26.1")

    include("net.fabricmc:fabric-language-kotlin:1.13.12+kotlin.2.4.0")
    implementation(project(":common"))
}

tasks.processResources {
    dependsOn(":copyNativeLibs")
}

tasks.withType<KotlinCompile>().configureEach {
    compilerOptions.jvmTarget.set(JvmTarget.fromTarget(targetJavaVersion.toString()))
}