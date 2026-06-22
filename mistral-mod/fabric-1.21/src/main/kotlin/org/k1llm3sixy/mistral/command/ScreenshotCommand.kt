package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.arguments.StringArgumentType
import com.mojang.brigadier.builder.LiteralArgumentBuilder
import com.mojang.brigadier.context.CommandContext
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import org.k1llm3sixy.mistral.Mistral
import org.k1llm3sixy.mistral.gui.ScreenshotDescriptionScreen
import org.k1llm3sixy.mistral.io.ScreenshotChooser
import org.k1llm3sixy.mistral.service.IMistralService
import org.k1llm3sixy.mistral.ui.showError
import org.k1llm3sixy.mistral.ui.showSuccess

class ScreenshotCommand(private val service: IMistralService) : ICommand {
    override fun build(): LiteralArgumentBuilder<FabricClientCommandSource> =
        ClientCommandManager.literal("screenshot")
            .executes { uploadAnyScreenshot(it) }
            .then(
                ClientCommandManager.argument("путь", StringArgumentType.greedyString())
                    .executes { uploadGameScreenshot(it) }
            )

    private fun uploadGameScreenshot(ctx: CommandContext<FabricClientCommandSource>): Int {
        val path = StringArgumentType.getString(ctx, "путь")
        val player = ctx.source.player
        val client = ctx.source.client

        val pos = player.entityPos
        val x = pos.x.toInt()
        val y = pos.y.toInt()
        val z = pos.z.toInt()

        client.execute {
            client.setScreen(ScreenshotDescriptionScreen(client.currentScreen) {
                performUpload(ctx, path, "$x $y $z", it)
            })
        }

        return 1
    }

    private fun uploadAnyScreenshot(ctx: CommandContext<FabricClientCommandSource>): Int {
        val client = ctx.source.client

        Mistral.scope.launch {
            val selectedFile = ScreenshotChooser().open() ?: return@launch

            client.execute {
                val screen = ScreenshotDescriptionScreen(client.currentScreen) {
                    performUpload(ctx, selectedFile.absolutePath, "***", it)
                }
                client.setScreen(screen)
            }
        }

        return 1
    }

    private fun performUpload(
        ctx: CommandContext<FabricClientCommandSource>,
        path: String,
        coords: String,
        description: String
    ) {
        val player = ctx.source.player
        val client = ctx.source.client
        val toastManager = client.toastManager

        Mistral.scope.launch {
            val result = service.uploadScreenshot(path, player.name.string, coords, description)

            client.execute {
                result
                    .onSuccess {
                        toastManager.showSuccess(client, "Фото успешно улетело!")
                    }
                    .onFailure {
                        toastManager.showError(client, "Ошибка отправки. Проверьте логи")
                    }
            }
        }
    }

}