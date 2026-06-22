package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.builder.LiteralArgumentBuilder
import com.mojang.brigadier.context.CommandContext
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import net.minecraft.text.Text
import org.k1llm3sixy.mistral.Mistral
import org.k1llm3sixy.mistral.io.SchematicChooser
import org.k1llm3sixy.mistral.service.IMistralService
import org.k1llm3sixy.mistral.ui.showError
import org.k1llm3sixy.mistral.ui.showSuccess

class SchematicCommand(private val service: IMistralService) : ICommand {
    override fun build(): LiteralArgumentBuilder<FabricClientCommandSource> =
        ClientCommandManager.literal("schematic")
            .executes { execute(it) }

    private fun execute(ctx: CommandContext<FabricClientCommandSource>): Int {
        val player = ctx.source.player
        val client = ctx.source.client
        val toastManager = client.toastManager

        Mistral.scope.launch {
            val file = SchematicChooser().open() ?: return@launch

            client.execute {
                ctx.source.sendFeedback(Text.literal("§b📂 Файл §f«${file.name}» §bвыбран! §e🚀 Отправка...§r"))
            }

            val result = service.uploadSchematic(file.absolutePath, player.name.string)

            client.execute {
                result
                    .onSuccess {
                        toastManager.showSuccess(client, "Схематика успешно улетела!")
                    }
                    .onFailure {
                        toastManager.showError(client, "Не удалось отправить схематику. Проверьте логи")
                    }
            }
        }

        return 1
    }

}