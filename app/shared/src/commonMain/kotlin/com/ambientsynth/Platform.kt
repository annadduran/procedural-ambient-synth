package com.ambientsynth

interface Platform {
    val name: String
}

expect fun getPlatform(): Platform
