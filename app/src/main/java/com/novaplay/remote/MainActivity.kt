package com.novaplay.remote

import android.app.Activity
import android.os.Bundle
import android.graphics.Color
import android.widget.TextView
import android.view.Gravity

class MainActivity : Activity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val title = TextView(this).apply {
            text = "NOVAPLAY"
            textSize = 32f
            setTextColor(Color.rgb(255, 128, 0))
            gravity = Gravity.CENTER
            setBackgroundColor(Color.BLACK)
        }

        setContentView(title)
    }
}
