package org.k1llm3sixy.mistral.command

import com.mojang.brigadier.arguments.StringArgumentType
import com.mojang.brigadier.builder.LiteralArgumentBuilder
import com.mojang.brigadier.context.CommandContext
import kotlinx.coroutines.launch
import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager
import net.fabricmc.fabric.api.client.command.v2.FabricClientCommandSource
import net.minecraft.network.chat.Component
import org.k1llm3sixy.mistral.Mistral
import org.k1llm3sixy.mistral.service.IMistralService

class ScreenshotCommand(private val service: IMistralService) : ICommand {
    override fun build(): LiteralArgumentBuilder<FabricClientCommandSource> =
        ClientCommandManager.literal("screenshot")
            .then(
                ClientCommandManager.argument("путь", StringArgumentType.greedyString())
                    .executes { execute(it) }
            )

    private fun execute(ctx: CommandContext<FabricClientCommandSource>): Int {
        val path = StringArgumentType.getString(ctx, "путь")
        val player = ctx.source.player

        val pos = player.position()
        val x = pos.x.toInt()
        val y = pos.y.toInt()
        val z = pos.z.toInt()

        Mistral.scope.launch {
            val result = service.uploadScreenshot(
                path, player.name.string, "$x $y $z"
            )

            ctx.source.client.execute {
                result.onSuccess {
                    ctx.source.sendFeedback(Component.literal("§a✔ §lСкриншот успешно улетел в Discord! §d✨§r"))
                }.onFailure {
                    ctx.source.sendError(Component.literal("§c❌ Не удалось отправить скриншот. Проверьте логи"))
                }
            }
        }

        return 1
    }

}