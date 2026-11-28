package com.example.moneytracker

import android.app.Application
import dagger.hilt.android.HiltAndroidApp

/**
 * Application class wired with Hilt. All DI graph entry points live here.
 */
@HiltAndroidApp
class MoneyApp : Application()
