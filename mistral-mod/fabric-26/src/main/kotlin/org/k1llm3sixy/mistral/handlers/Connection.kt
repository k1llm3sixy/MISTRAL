package org.k1llm3sixy.mistral.handlers

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents
import org.k1llm3sixy.mistral.platform.MistralPlatform

object Connection {
    fun register() {
        ClientPlayConnectionEvents.DISCONNECT.register { listener, mc ->
            val address = listener.connection.remoteAddress.toString()
            val nickname = mc.gameProfile.name

            if (address.contains("pixel-craft", true)) {
                CoroutineScope(Dispatchers.IO).launch {
                    MistralPlatform.onPlayerDisconnect(nickname)
                }
            }
        }
    }
}