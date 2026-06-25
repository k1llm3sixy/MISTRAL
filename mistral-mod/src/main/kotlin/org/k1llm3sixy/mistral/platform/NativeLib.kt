package org.k1llm3sixy.mistral.platform

import org.scijava.nativelib.NativeLoader

object NativeLib {
    init {
        NativeLoader.loadLibrary("mistral_native")
    }

    external fun send_schematic(filePath: String, nick: String): String?
    external fun send_screenshot(filePath: String, nick: String, pos: String, description: String): String?
    external fun send_disconnect(nick: String): String?
    external fun send_link(code: Int, uuid: String): String?
    external fun init_rpc()
}