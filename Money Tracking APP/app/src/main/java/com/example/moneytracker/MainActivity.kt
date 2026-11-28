package com.example.moneytracker

import android.os.Bundle
import androidx.activity.ComponentActivity
import dagger.hilt.android.AndroidEntryPoint

/**
 * Single Activity host. Step 1 keeps this minimal so the project skeleton
 * compiles before the Compose UI lands in step 5. The full setContent + theme
 * wiring is restored in step 5 once [com.example.moneytracker.ui.MoneyTrackerApp]
 * and the theme exist.
 */
@AndroidEntryPoint
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
    }
}
