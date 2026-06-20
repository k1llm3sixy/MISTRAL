package org.k1llm3sixy.mistral

import net.fabricmc.api.ClientModInitializer
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents
import org.k1llm3sixy.mistral.command.Commands
import org.k1llm3sixy.mistral.handlers.Connection
import org.k1llm3sixy.mistral.platform.MistralPlatform

class MistralClient : ClientModInitializer {
    override fun onInitializeClient() {
        Commands.register()
        Connection.register()
        MistralPlatform.initRpc()

        ClientLifecycleEvents.CLIENT_STOPPING.register {
            Mistral.stop()
        }
    }

}