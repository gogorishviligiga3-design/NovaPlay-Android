package dev.couchjet.android

import org.json.JSONObject
import java.net.Socket
import kotlin.concurrent.thread

class LocalCompanionClient(
    private val onConnected: () -> Unit,
    private val onDisconnected: () -> Unit
) {
    @Volatile private var socket: Socket? = null
    @Volatile private var connected = false

    fun connect(hostAddress: String, code: String) {
        thread(name = "NovaPlay-Companion-Client") {
            try {
                val peer = Socket(hostAddress, LocalCompanionHost.PORT)
                socket = peer

                val reader = peer.getInputStream().bufferedReader()
                val writer = peer.getOutputStream().bufferedWriter()

                writer.write(
                    JSONObject()
                        .put("type", "pair")
                        .put("code", code)
                        .toString()
                )
                writer.newLine()
                writer.flush()

                val response = reader.readLine()
                if (JSONObject(response ?: "{}").optString("type") != "paired") {
                    peer.close()
                    return@thread
                }

                connected = true
                onConnected()

                while (!peer.isClosed && reader.readLine() != null) {
                    // Host messages can be handled here later.
                }
            } catch (_: Exception) {
                // Connection failed or was closed.
            } finally {
                connected = false
                try { socket?.close() } catch (_: Exception) {}
                socket = null
                onDisconnected()
            }
        }
    }

    fun sendInput(input: JSONObject) {
        if (!connected) return
        thread(name = "NovaPlay-Companion-Input") {
            try {
                val writer = socket?.getOutputStream()?.bufferedWriter()
                writer?.write(input.toString())
                writer?.newLine()
                writer?.flush()
            } catch (_: Exception) {
                // Connection lost.
            }
        }
    }

    fun disconnect() {
        connected = false
        try { socket?.close() } catch (_: Exception) {}
        socket = null
    }
}
