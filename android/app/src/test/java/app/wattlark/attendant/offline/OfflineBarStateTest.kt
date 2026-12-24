package app.wattlark.attendant.offline

import app.wattlark.attendant.R
import app.wattlark.attendant.contact.ServerState
import app.wattlark.attendant.ui.offline.BarTone
import app.wattlark.attendant.ui.offline.offlineBar
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

/** One text for each state in contracts/app-ui.md "The bar". */
class OfflineBarStateTest {
    @Test
    fun f013_as2_2_offline_says_how_many_wait() {
        assertEquals("Offline" to BarTone.Plain, bar(ServerState.Away(0), waiting = 0))
        assertEquals("Offline · 1 waiting to send" to BarTone.Plain, bar(ServerState.Away(0), waiting = 1))
        assertEquals("Offline · 3 waiting to send" to BarTone.Plain, bar(ServerState.Away(0), waiting = 3))
    }

    @Test
    fun f013_as2_3_back_online_says_that_it_sends_then_goes() {
        assertEquals("Back online · sending 3" to BarTone.Highlight, bar(ServerState.Sending, waiting = 3))
        assertEquals("Back online · sending 1" to BarTone.Highlight, bar(ServerState.Sending, waiting = 1))
        assertEquals("Back online" to BarTone.Highlight, bar(ServerState.Sending, waiting = 0))
        assertEquals("Back online" to BarTone.Highlight, bar(ServerState.Done, waiting = 0))
        assertNull(bar(ServerState.Here, waiting = 1))
    }

    @Test
    fun f013_as2_2_a_server_that_takes_nothing_says_why() {
        assertEquals("The server is not recording" to BarTone.Warning, bar(ServerState.NotRecording, waiting = 0))
        assertEquals("The server is not recording · 1 waiting" to BarTone.Warning, bar(ServerState.NotRecording, waiting = 1))
        assertEquals("The server is not recording · 3 waiting" to BarTone.Warning, bar(ServerState.NotRecording, waiting = 3))
        assertEquals("Update the app to send" to BarTone.Warning, bar(ServerState.TooOld, waiting = 0))
        assertEquals("Update the app to send · 1 waiting" to BarTone.Warning, bar(ServerState.TooOld, waiting = 1))
        assertEquals("Update the app to send · 3 waiting" to BarTone.Warning, bar(ServerState.TooOld, waiting = 3))
    }

    private fun bar(server: ServerState, waiting: Int): Pair<String, BarTone>? = offlineBar(server, waiting)?.let { bar ->
        val text = if (bar.waiting == 0) string(bar.message.alone) else plural(checkNotNull(bar.message.counted), bar.waiting)
        text to bar.message.tone
    }

    private fun string(id: Int) = element("string", R.string::class.java, id).textContent

    private fun plural(id: Int, count: Int): String {
        val items = element("plurals", R.plurals::class.java, id).getElementsByTagName("item")
        val quantity = if (count == 1) "one" else "other"
        val item = (0 until items.length).map { items.item(it) as Element }.single { it.getAttribute("quantity") == quantity }
        return item.textContent.format(count)
    }

    private fun element(tag: String, names: Class<*>, id: Int): Element {
        val name = names.fields.single { it.getInt(null) == id }.name
        val all = resources.getElementsByTagName(tag)
        return (0 until all.length).map { all.item(it) as Element }.single { it.getAttribute("name") == name }
    }

    private companion object {
        val resources: Element =
            DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File("src/main/res/values/strings.xml")).documentElement
    }
}
