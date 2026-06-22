package org.k1llm3sixy.mistral.gui

import net.minecraft.client.gui.components.Button
import net.minecraft.client.gui.components.EditBox
import net.minecraft.client.gui.components.Tooltip
import net.minecraft.client.gui.screens.Screen
import net.minecraft.network.chat.Component

class ScreenshotDescriptionScreen(
    private val parent: Screen?,
    private val callback: (String) -> Unit,
) : Screen(Component.literal("Описание скриншота")) {
    private lateinit var editBox: EditBox
    private lateinit var button: Button

    override fun init() {
        super.init()

        editBox = EditBox(
            font,
            width / 2 - 100,
            height / 2 - 20,
            200,
            20,
            Component.literal("Введите текст...")
        )
        editBox.setMaxLength(255)
        editBox.setTooltip(Tooltip.create(Component.literal("Введите описание к фото (необязательно)")))
        addRenderableWidget(editBox)

        button = Button.builder(
            Component.literal("Отправить")
        ) {
            callback(editBox.value)
            minecraft.setScreen(parent)
        }.bounds(width / 2 - 50, height / 2 + 10, 100, 20).build()

        addRenderableWidget(button)
    }
}