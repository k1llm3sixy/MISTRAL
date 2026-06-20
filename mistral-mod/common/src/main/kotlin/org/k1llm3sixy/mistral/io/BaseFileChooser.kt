package org.k1llm3sixy.mistral.io

import org.lwjgl.PointerBuffer
import org.lwjgl.system.MemoryUtil
import org.lwjgl.util.tinyfd.TinyFileDialogs
import java.io.File

abstract class BaseFileChooser(
    private val title: String,
    private val extensions: List<String>,
    private val description: String,
) : IFileChooser {
    override fun open(): File? {
        val patternString = extensions.joinToString(";") { "*$it" }

        val patterns = PointerBuffer.allocateDirect(1)
        patterns.put(MemoryUtil.memUTF8(patternString))
        patterns.flip()

        val path = TinyFileDialogs.tinyfd_openFileDialog(
            title,
            File(System.getProperty("user.dir")).absolutePath,
            patterns,
            description,
            false
        )

        return path?.let { File(it) }
    }
}