package dev.couchjet.android

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.foundation.gestures.detectTapGestures

@Composable
fun CompanionGamepad(
    onInput: (String, Boolean) -> Unit
) {
    @Composable
    fun PadButton(label: String, key: String) {
        Button(
            onClick = {},
            modifier = Modifier
                .size(64.dp)
                .pointerInput(key) {
                    detectTapGestures(
                        onPress = {
                            onInput(key, true)
                            tryAwaitRelease()
                            onInput(key, false)
                        }
                    )
                },
            shape = CircleShape,
            contentPadding = PaddingValues(0.dp)
        ) {
            Text(label)
        }
    }

    Column(
        modifier = Modifier.fillMaxWidth().padding(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            PadButton("L1", "L1")
            PadButton("R1", "R1")
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                PadButton("↑", "UP")
                Row {
                    PadButton("←", "LEFT")
                    PadButton("→", "RIGHT")
                }
                PadButton("↓", "DOWN")
            }

            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Row {
                    PadButton("△", "TRIANGLE")
                    PadButton("○", "CIRCLE")
                }
                Row {
                    PadButton("□", "SQUARE")
                    PadButton("×", "CROSS")
                }
            }
        }

        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            PadButton("L2", "L2")
            PadButton("R2", "R2")
        }
    }
}
