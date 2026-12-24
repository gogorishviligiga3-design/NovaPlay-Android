package dev.couchjet.android

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.json.JSONObject

@Composable
fun DualPhoneScreen(onBack: () -> Unit) {
    var hosting by remember { mutableStateOf(false) }
    var joining by remember { mutableStateOf(false) }
    var hostAddress by remember { mutableStateOf("") }
    var code by remember { mutableStateOf("") }
    var status by remember { mutableStateOf("Not connected") }
    var lastInput by remember { mutableStateOf("No input received") }
    var host by remember { mutableStateOf<LocalCompanionHost?>(null) }
    var client by remember { mutableStateOf<LocalCompanionClient?>(null) }

    DisposableEffect(Unit) {
        onDispose {
            host?.stop()
            client?.disconnect()
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        Text("Dual Phone Controller", style = MaterialTheme.typography.headlineSmall)
        Text("Both phones must be connected to the same Wi-Fi network.")

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Button(onClick = {
                client?.disconnect()
                client = null
                if (host == null) {
                    host = LocalCompanionHost(
                        onConnected = { status = "Phone 2 connected" },
                        onInput = { input ->
                            val key = input.optString("key", "Unknown")
                            val pressed = input.optBoolean("pressed", false)
                            lastInput = "$key: ${if (pressed) "Pressed" else "Released"}"
                        }
                    ).also { it.start() }
                }
                hosting = true
                joining = false
                status = "Waiting for Phone 2"
            }) {
                Text("Host")
            }

            OutlinedButton(onClick = {
                host?.stop()
                host = null
                hosting = false
                joining = true
                status = "Enter Phone 1 details"
            }) {
                Text("Join")
            }
        }

        if (hosting) {
            Text("Pairing code", style = MaterialTheme.typography.titleMedium)
            Text(
                host?.pairingCode() ?: "Starting...",
                style = MaterialTheme.typography.headlineLarge
            )
            Text("Enter this code on Phone 2.")
        }

        if (joining) {
            OutlinedTextField(
                value = hostAddress,
                onValueChange = { hostAddress = it },
                label = { Text("Phone 1 local IP address") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth()
            )
            OutlinedTextField(
                value = code,
                onValueChange = { code = it.filter(Char::isDigit).take(6) },
                label = { Text("6-digit pairing code") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth()
            )
            Button(
                enabled = hostAddress.isNotBlank() && code.length == 6,
                onClick = {
                    client?.disconnect()
                    client = LocalCompanionClient(
                        onConnected = { status = "Paired with Phone 1" },
                        onDisconnected = { status = "Disconnected" }
                    ).also { it.connect(hostAddress.trim(), code) }
                    status = "Connecting..."
                }
            ) {
                Text("Connect")
            }
        }

        if (status == "Paired with Phone 1") {
            CompanionGamepad { key, pressed ->
                client?.sendInput(
                    JSONObject()
                        .put("type", "button")
                        .put("key", key)
                        .put("pressed", pressed)
                )
            }
        }

        Text("Status: $status")
        Text("Phone 2 input: $lastInput")
        Spacer(Modifier.weight(1f))
        OutlinedButton(onClick = onBack) {
            Text("Back")
        }
    }
}
