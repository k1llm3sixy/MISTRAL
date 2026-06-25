package org.k1llm3sixy.mistral.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.DeathScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(DeathScreen.class)
public class DeathScreenMixin extends Screen {
    protected DeathScreenMixin(Component title) {
        super(title);
    }

    @Unique
    private LocalPlayer getPlayer() {
        return Minecraft.getInstance().player;
    }

    @Inject(method = "init", at = @At("TAIL"))
    void addCopyButton(CallbackInfo ci) {
        int y = this.height / 4 + 96 + 24;
        int x = this.width / 2 - 85;
        this.addRenderableWidget(Button.builder(Component.literal("Скопировать координаты"), (button) -> {
            LocalPlayer player = getPlayer();

            if (player != null) {
                String posStr = (int) player.getX() + " " + (int) player.getY() + " " + (int) player.getZ();
                Minecraft.getInstance().keyboardHandler.setClipboard(posStr);
                button.active = false;
                button.setMessage(Component.literal("Скопировано!"));
            }
        }).bounds(x, y, 170, 20).build());
    }
}

