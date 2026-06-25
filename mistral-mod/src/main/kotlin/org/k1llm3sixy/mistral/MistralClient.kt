package org.k1llm3sixy.mistral

import net.dimaskama.mcef.api.MCEFApi
import net.fabricmc.api.ClientModInitializer
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents
import org.k1llm3sixy.mistral.command.Commands
import org.k1llm3sixy.mistral.handlers.Connection
import org.k1llm3sixy.mistral.input.KeyBindings
import org.k1llm3sixy.mistral.platform.MistralPlatform

class MistralClient : ClientModInitializer {
    override fun onInitializeClient() {
        Commands.register()
        Connection.register()
        KeyBindings.register()
        MistralPlatform.initRpc()
        MCEFApi.initialize()

        ClientLifecycleEvents.CLIENT_STOPPING.register {
            Mistral.stop()
        }
    }

}