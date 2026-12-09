pluginManagement {
    repositories {
        google()
        // Fallback for environments where dl.google.com is unreachable.
        // CI resolves everything from google() first.
        maven("https://maven.aliyun.com/repository/google") {
            name = "GoogleMirror"
        }
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        maven("https://maven.aliyun.com/repository/google") {
            name = "GoogleMirror"
        }
        mavenCentral()
    }
}

rootProject.name = "hostmetrics-android"
include(":app")
