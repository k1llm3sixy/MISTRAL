plugins {
    kotlin("jvm") version "2.4.0" apply false
}

val buildNativeLinux = tasks.register<Exec>("buildNativeLinux") {
    description = "Сборка нативной библиотеки под линукс"
    workingDir = File(rootDir, "../mistral-native")
    commandLine("cargo", "build", "--release")
}

val buildNativeWindows = tasks.register<Exec>("buildNativeWindows") {
    description = "Сборка нативной библиотеки под винду"
    workingDir = File(rootDir, "../mistral-native")
    commandLine("cargo", "build", "--release", "--target", "x86_64-pc-windows-gnu")
}

val copyNativeLibs = tasks.register<Copy>("copyNativeLibs") {
    description = "Копирование собранных библиотек по папкам"
    dependsOn(buildNativeLinux, buildNativeWindows)

    into(project(":common").layout.projectDirectory.dir("src/main/resources/natives"))

    into("linux_64") {
        from(File(rootDir, "../mistral-native/target/release/libmistral_native.so"))
    }

    into("windows_64") {
        from(File(rootDir, "../mistral-native/target/x86_64-pc-windows-gnu/release/mistral_native.dll"))
    }
}