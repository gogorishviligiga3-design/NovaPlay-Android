package dev.couchjet.android

import org.json.JSONObject
import java.net.ServerSocket
import java.net.Socket
import java.security.SecureRandom
import kotlin.concurrent.thread

class LocalCompanionHost(
    private val onConnected: () -> Unit,
    private val onInput: (JSONObject) -> Unit
) {
    companion object {
        const val PORT = 45872
    }

    private val code = "%06d".format(SecureRandom().nextInt(1_000_000))
    @Volatile private var server: ServerSocket? = null
    @Volatile private var client: Socket? = null

    fun pairingCode(): String = code

    fun start() {
        thread(name = "NovaPlay-Companion") {
            try {
                server = ServerSocket(PORT)
                while (!server!!.isClosed) {
                    val socket = server!!.accept()
                    client = socket
                    socket.use { peer ->
                        val reader = peer.getInputStream().bufferedReader()
                        val writer = peer.getOutputStream().bufferedWriter()

                        val first = reader.readLine() ?: return@use
                        val request = JSONObject(first)

                        if (request.optString("type") != "pair" ||
                            request.optString("code") != code
                        ) {
                            writer.write("""{"type":"rejected"}""")
                            writer.newLine()
                            writer.flush()
                            return@use
                        }

                        writer.write("""{"type":"paired"}""")
                        writer.newLine()
                        writer.flush()
                        onConnected()

                        while (!peer.isClosed) {
                            val line = reader.readLine() ?: break
                            onInput(JSONObject(line))
                        }
                    }
                }
            } catch (_: Exception) {
                // Host stopped or connection closed.
            }
        }
    }

    fun stop() {
        try { client?.close() } catch (_: Exception) {}
        try { server?.close() } catch (_: Exception) {}
    }
}
