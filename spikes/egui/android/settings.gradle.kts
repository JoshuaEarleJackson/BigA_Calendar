// THROWAWAY M2 spike: minimal GameActivity wrapper for the egui cdylib.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "spike-egui"
include(":app")
