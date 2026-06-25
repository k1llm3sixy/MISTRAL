package org.k1llm3sixy.mistral.input

import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper
import net.minecraft.client.KeyMapping
import net.minecraft.resources.Identifier
import org.k1llm3sixy.mistral.gui.MapScreen
import org.lwjgl.glfw.GLFW

object KeyBindings {
    private val CATEGORY = KeyMapping.Category.register(Identifier.fromNamespaceAndPath("mistral", "main_category"))
    private val mcefOpenKey = KeyMappingHelper.registerKeyMapping(
        KeyMapping(
            "key.mistral.open_map",
            GLFW.GLFW_KEY_J,
            CATEGORY
        )
    )

    fun register() {
        ClientTickEvents.END_CLIENT_TICK.register {
            while (mcefOpenKey.consumeClick()) {
                it.setScreenAndShow(MapScreen())
            }
        }
    }
}