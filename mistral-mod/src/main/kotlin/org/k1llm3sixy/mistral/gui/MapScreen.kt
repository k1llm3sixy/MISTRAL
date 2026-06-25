package org.k1llm3sixy.mistral.gui

import com.mojang.blaze3d.systems.RenderSystem
import com.mojang.blaze3d.textures.FilterMode
import net.dimaskama.mcef.api.MCEFApi
import net.dimaskama.mcef.api.MCEFBrowser
import net.minecraft.client.gui.GuiGraphicsExtractor
import net.minecraft.client.gui.render.TextureSetup
import net.minecraft.client.gui.screens.Screen
import net.minecraft.client.input.CharacterEvent
import net.minecraft.client.input.KeyEvent
import net.minecraft.client.input.MouseButtonEvent
import net.minecraft.client.renderer.RenderPipelines
import net.minecraft.client.renderer.state.gui.BlitRenderState
import net.minecraft.network.chat.Component
import org.joml.Matrix3x2f

class MapScreen : Screen(Component.empty()) {

    private var browser: MCEFBrowser? = null
    private val scale
        get() = minecraft.window.guiScale

    override fun init() {
        if (browser == null) {
            browser = MCEFApi.getInstance().createBrowser(
                "https://pixel-craft.ru/map/#world:0:0:0:1500:0:0:0:1:flat", false
            )
        }
        browser?.resize(width * scale, height * scale)
        browser?.setFocus(true)
    }

    override fun resize(width: Int, height: Int) {
        super.resize(width, height)

        browser?.resize(width * scale, height * scale)
    }

    override fun extractRenderState(
        guiGraphics: GuiGraphicsExtractor, mouseX: Int, mouseY: Int, partialTick: Float
    ) {
        val gpuTextureView = browser?.textureView
        if (gpuTextureView != null) {
            guiGraphics.guiRenderState.addGuiElement(
                BlitRenderState(
                    RenderPipelines.GUI_TEXTURED,
                    TextureSetup.singleTexture(
                        gpuTextureView, RenderSystem.getSamplerCache().getClampToEdge(FilterMode.LINEAR)
                    ),
                    Matrix3x2f(guiGraphics.pose()),
                    0,
                    0,
                    width,
                    height,
                    0.0f,
                    1.0f,
                    0.0f,
                    1.0f,
                    0xFFFFFFFF.toInt(),
                    guiGraphics.scissorStack.peek()
                )
            )
        }
        browser?.cursorType?.let { guiGraphics.requestCursor(it) }
    }

    override fun removed() {
        browser?.close()
        browser = null
    }

    override fun mouseClicked(event: MouseButtonEvent, doubled: Boolean): Boolean {
        val scaledEvent = MouseButtonEvent(
            event.x * scale,
            event.y * scale,
            event.buttonInfo
        )

        browser?.onMouseClicked(scaledEvent, doubled)
        return super.mouseClicked(event, doubled)
    }

    override fun mouseReleased(event: MouseButtonEvent): Boolean {
        val scaledEvent = MouseButtonEvent(
            event.x * scale,
            event.y * scale,
            event.buttonInfo
        )

        browser?.onMouseReleased(scaledEvent)
        return super.mouseReleased(event)
    }

    override fun mouseScrolled(
        mouseX: Double, mouseY: Double, horizontalAmount: Double, verticalAmount: Double
    ): Boolean {
        browser?.onMouseScrolled(mouseX.toInt(), mouseY.toInt(), verticalAmount)
        return super.mouseScrolled(mouseX, mouseY, horizontalAmount, verticalAmount)
    }

    override fun mouseMoved(x: Double, y: Double) {
        browser?.onMouseMoved((x * scale).toInt(), (y * scale).toInt())
        super.mouseMoved(x, y)
    }

    override fun keyPressed(event: KeyEvent): Boolean {
        browser?.onKeyPressed(event)
        return super.keyPressed(event)
    }

    override fun keyReleased(event: KeyEvent): Boolean {
        browser?.onKeyReleased(event)
        return super.keyReleased(event)
    }

    override fun charTyped(event: CharacterEvent): Boolean {
        browser?.onCharTyped(event)
        return super.charTyped(event)
    }
}