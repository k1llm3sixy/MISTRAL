pluginManagement {
    repositories {
        maven("https://maven.fabricmc.net/") {
            name = "Fabric"
        }
        gradlePluginPortal()
    }
}

rootProject.name = "mistral-parent"

include("common")
include("fabric-1.21")
include("fabric-26")
