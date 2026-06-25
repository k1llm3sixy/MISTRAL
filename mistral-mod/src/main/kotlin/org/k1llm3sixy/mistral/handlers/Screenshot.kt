package org.k1llm3sixy.mistral.handlers

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import net.minecraft.client.Minecraft
import net.minecraft.client.gui.components.ChatComponent
import net.minecraft.network.chat.ClickEvent
import net.minecraft.network.chat.Component
import java.io.File
import kotlin.time.Duration.Companion.milliseconds

object Screenshot {
    @JvmStatic
    fun handleScreenshotCallback(gameDir: File) {
        CoroutineScope(Dispatchers.IO).launch {
            val screenshotsDir = File(gameDir, "screenshots")

            delay(400.milliseconds)

            if (!screenshotsDir.exists()) return@launch
            val lastSavedScreenshot = screenshotsDir.listFiles { _, name -> name.endsWith("png") }
                ?.maxByOrNull { it.lastModified() } ?: return@launch

            if (!lastSavedScreenshot.exists()) return@launch

            val absolutePath = lastSavedScreenshot.absolutePath.replace("\\", "/")

            val button = Component.literal("§6« §e📷 Мистраль скриншот §6» ")
                .append(
                    Component.literal("§z §a⚡ §l[Отправить]")
                        .withStyle {
                            it.withClickEvent(ClickEvent.RunCommand("/mistral screenshot $absolutePath"))
                        })

            val mc = Minecraft.getInstance()
            mc.execute {
                sendMessage(button)
            }
        }
    }

    private fun sendMessage(message: Component) {
        val mc = Minecraft.getInstance()

        try {
            val chatField = mc.gui.javaClass.getField("chat")
            val chatComponent = chatField.get(mc.gui) as? ChatComponent
            chatComponent?.addClientSystemMessage(message)
            return
        } catch (e: Exception) {
            println("26.1 chat не найден")
        }

        try {
            val hudField = mc.gui.javaClass.getField("hud")
            val hudObject = hudField.get(mc.gui)
            val chatField = hudObject.javaClass.getField("chat")
            val chatComponent = chatField.get(hudObject) as? ChatComponent
            chatComponent?.addClientSystemMessage(message)
        } catch (e: Exception) {
            println("не удалось найти компонент чата ни в gui, ни в hud")
        }
    }
}