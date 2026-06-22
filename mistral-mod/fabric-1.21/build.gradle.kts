import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    kotlin("jvm") version "2.4.0"
    id("fabric-loom") version "1.17-SNAPSHOT"
}

version = project.property("mod_version") as String
group = project.property("maven_group") as String

base {
    archivesName.set(project.property("v121_base_name") as String)
}

val targetJavaVersion = 21
java { toolchain.languageVersion = JavaLanguageVersion.of(targetJavaVersion) }

sourceSets {
    main {
        kotlin.srcDir("../common/src/main/kotlin")
        resources.srcDir("../common/src/main/resources")
    }
}

dependencies {
    minecraft("com.mojang:minecraft:1.21.10")
    mappings("net.fabricmc:yarn:1.21.10+build.3")

    modImplementation("net.fabricmc:fabric-loader:0.19.3")
    modImplementation("net.fabricmc:fabric-language-kotlin:1.13.12+kotlin.2.4.0")
    modImplementation("net.fabricmc.fabric-api:fabric-api:0.138.4+1.21.10")

    modImplementation("org.scijava:native-lib-loader:2.5.0")
    include("org.scijava:native-lib-loader:2.5.0")

    include("net.fabricmc:fabric-language-kotlin:1.13.12+kotlin.2.4.0")

    implementation(project(":common"))
}

tasks.processResources {
    dependsOn(":copyNativeLibs")
}

tasks.withType<KotlinCompile>().configureEach {
    compilerOptions.jvmTarget.set(JvmTarget.fromTarget(targetJavaVersion.toString()))
}