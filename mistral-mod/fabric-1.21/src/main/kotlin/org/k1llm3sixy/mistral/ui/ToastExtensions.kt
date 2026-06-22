package org.k1llm3sixy.mistral.ui

import net.minecraft.client.MinecraftClient
import net.minecraft.client.toast.SystemToast
import net.minecraft.client.toast.ToastManager
import net.minecraft.text.Text

fun ToastManager.showSuccess(client: MinecraftClient, description: String) {
    this.add(
        SystemToast.create(
            client,
            SystemToast.Type.PERIODIC_NOTIFICATION,
            Text.literal("[Мистраль]"),
            Text.literal(description)
        )
    )
}

fun ToastManager.showError(client: MinecraftClient, description: String) {
    this.add(
        SystemToast.create(
            client,
            SystemToast.Type.PACK_LOAD_FAILURE,
            Text.literal("[Мистраль]"),
            Text.literal(description)
        )
    )
}