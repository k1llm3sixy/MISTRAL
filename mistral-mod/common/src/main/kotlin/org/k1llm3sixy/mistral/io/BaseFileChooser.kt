package org.k1llm3sixy.mistral.io

import org.lwjgl.system.MemoryUtil
import org.lwjgl.util.tinyfd.TinyFileDialogs
import java.io.File

abstract class BaseFileChooser(
    private val title: String,
    private val extensions: List<String>,
    private val description: String,
) : IFileChooser {
    override fun open(): File? {
        val filterPatterns = extensions.map { "*.$it" }.toTypedArray()

        val patterns = MemoryUtil.memAllocPointer(filterPatterns.size)
        val buffers = filterPatterns.map { MemoryUtil.memUTF8(it) }

        buffers.forEach { patterns.put(MemoryUtil.memAddress(it)) }
        patterns.flip()

        val path = TinyFileDialogs.tinyfd_openFileDialog(
            title,
            File(System.getProperty("user.home")).absolutePath,
            patterns,
            description,
            false
        )

        buffers.forEach { MemoryUtil.memFree(it) }
        MemoryUtil.memFree(patterns)

        return path?.let { File(it) }
    }
}