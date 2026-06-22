package org.k1llm3sixy.mistral.command

import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback
import org.k1llm3sixy.mistral.Mistral

object Commands {
    fun register() {
        val screenshotCmd = ScreenshotCommand(Mistral.service)
        val schematicCmd = SchematicCommand(Mistral.service)
        val linkCmd = LinkCommand(Mistral.service)

        ClientCommandRegistrationCallback.EVENT.register { dispatcher, _ ->
            dispatcher.register(
                ClientCommandManager.literal("mistral")
                    .then(screenshotCmd.build())
                    .then(schematicCmd.build())
                    .then(linkCmd.build())
            )
        }
    }
}