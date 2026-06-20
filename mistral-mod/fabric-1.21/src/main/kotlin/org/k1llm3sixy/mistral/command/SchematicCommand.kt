package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.builder.LiteralArgumentBuilder
import com.mojang.brigadier.context.CommandContext
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import net.minecraft.network.chat.Component
import org.k1llm3sixy.mistral.Mistral
import org.k1llm3sixy.mistral.io.SchematicChooser
import org.k1llm3sixy.mistral.service.IMistralService

class SchematicCommand(private val service: IMistralService) : ICommand {
    override fun build(): LiteralArgumentBuilder<FabricClientCommandSource> =
        ClientCommandManager.literal("schematic")
            .executes { execute(it) }

    private fun execute(ctx: CommandContext<FabricClientCommandSource>): Int {
        val player = ctx.source.player
        val client = ctx.source.client

        Mistral.scope.launch {
            val file = SchematicChooser().open() ?: return@launch

            client.execute {
                ctx.source.sendFeedback(Component.literal("§b📂 Файл §f«${file.name}» §bвыбран! §e🚀 Отправка...§r"))
            }

            val result = service.uploadSchematic(file.absolutePath, player.name.string)

            client.execute {
                result
                    .onSuccess {
                        ctx.source.sendFeedback(Component.literal("§a✔ §lСхематика успешно улетела в Discord! §d✨§r"))
                    }
                    .onFailure {
                        ctx.source.sendError(Component.literal("§c❌ Не удалось отправить схематику. Проверьте логи"))
                    }
            }
        }

        return 1
    }

}