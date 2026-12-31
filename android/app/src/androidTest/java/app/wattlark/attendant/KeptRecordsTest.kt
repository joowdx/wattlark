package app.wattlark.attendant

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteException
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isRoot
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordResult
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.KeystoreTokenCipher
import app.wattlark.attendant.lock.ChosenPin
import app.wattlark.attendant.lock.KeystorePinKey
import app.wattlark.attendant.lock.TriedPin
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.NotSaved
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.Sender
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.ShopDb
import app.wattlark.attendant.records.SystemTabletClock
import app.wattlark.attendant.ui.enrol.EnrolMode
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.update.FakeInstaller
import app.wattlark.attendant.update.FakePackages
import app.wattlark.attendant.update.UpdateDownload
import app.wattlark.attendant.update.UpdateStore
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** What waits on the tablet cannot be lost, changed or hidden (013 US5). */
@RunWith(AndroidJUnit4::class)
class KeptRecordsTest : ScreenTest() {
    private val context: Context = InstrumentationRegistry.getInstrumentation().targetContext
    private val name = "kept-test-${System.nanoTime()}"
    private val open = mutableListOf<ShopDb>()
    private var kills = 0

    @After
    fun remove() {
        open.forEach { it.close() }
        (0..kills).forEach { context.deleteDatabase("$name-$it.db") }
        context.cacheDir.listFiles { file -> file.name.startsWith(name) }?.forEach { it.deleteRecursively() }
    }

    @Test
    fun f013_as5_1_a_record_is_kept_when_the_app_is_killed_before_the_answer(): Unit = runBlocking {
        val store = opened()
        val here = store.enrolled("p1")
        store.wait(here, "a1", content = """{"n":1}""")
        store.ask(here, "a2")

        killed()
        val after = opened()

        val kept = after.records.first()
        assertEquals(listOf("a1", "a2"), kept.map { it.made.key })
        assertEquals("nobody waits for an answer any more", setOf(RecordState.Waiting), kept.map { it.state }.toSet())
        assertEquals("""{"n":1}""", kept.first().made.content)
        assertEquals(3L, after.wait(after.enrolments().single(), "a3").seq)
    }

    @Test
    fun f013_as5_1_an_update_keeps_every_record(): Unit = runBlocking {
        val store = opened()
        store.wait(store.enrolled("p1"), "a1")
        killed()

        val updated = opened(ADDS_A_COLUMN)

        assertEquals(listOf("a1"), updated.records.first().map { it.made.key })
        assertEquals(2L, updated.wait(updated.enrolments().single(), "a2").seq)
        assertEquals("4", updated.setting("user_version"))
    }

    @Test
    fun f013_as5_1_a_new_tablet_gets_the_same_database_as_an_updated_one(): Unit = runBlocking {
        val new = opened(ADDS_A_COLUMN)

        assertEquals("4", new.setting("user_version"))
        assertEquals(1L, new.wait(new.enrolled("p1"), "a1").seq)
        assertTrue("note" in columnsOfRecords())
    }

    @Test
    fun f013_as5_1_an_update_that_fails_half_way_changes_nothing(): Unit = runBlocking {
        val store = opened()
        store.wait(store.enrolled("p1"), "a1")
        killed()

        val failing = opened({ db ->
            ADDS_A_COLUMN(db)
            db.execSQL("DELETE FROM records")
            throw SQLiteException("no room")
        })
        assertThrows(NotSaved::class.java) { runBlocking { failing.records.first() } }
        failing.close()

        val updated = opened(ADDS_A_COLUMN)
        assertEquals(listOf("a1"), updated.records.first().map { it.made.key })
    }

    @Test
    fun f013_sc007_nothing_is_lost_by_a_crash_a_restart_and_an_update(): Unit = runBlocking {
        var store = opened()
        val here = store.enrolled("p1")
        repeat(10) { store.wait(here, "crash-$it") }
        killed()
        store = opened()
        repeat(10) { store.add(here, newRecord("restart-$it", boot = 2, elapsedMs = it.toLong()), RecordState.Waiting) }
        store.close()
        store = opened(ADDS_A_COLUMN)
        repeat(10) { store.ask(here, "update-$it") }
        killed()
        store = opened(ADDS_A_COLUMN)

        val arrived = mutableListOf<String>()
        val clock = MadeClock(store, SystemTabletClock(context), this)
        val sender = Sender(store, clock, ShopCache(store, clock)) { _, request ->
            arrived += request.records.map { it.key }
            ApiResult.Ok(RecordsAnswer(request.records.map { RecordResult(it.seq, it.key, RecordOutcome.Held, JsonObject(emptyMap())) }, through = request.records.last().seq))
        }
        assertTrue(sender.sendWaiting())

        val made = listOf("crash", "restart", "update").flatMap { part -> List(10) { "$part-$it" } }
        assertEquals(made, arrived)
        assertEquals(0, store.records.first().size)
    }

    @Test
    fun f013_as5_2_no_screen_changes_or_deletes_what_waits() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        shop.answer("POST records/shift_open", OfflineSaleTest.EMPTY_SHIFT)
        showHome()
        openShift()
        see(spoken("Regular wash"))
        shop.cutOff()
        see("Offline")
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("Confirm"))
        openTab("Stock")
        tap(button("Count the shelf"))
        type("Counted Detergent (sachet)", "20")
        tap(button("Record count"))
        val waiting = kept()
        assertEquals(2, waiting.size)

        openTab("Shift")
        see("Includes")
        offersNoChange()
        tap(spoken("More for the sale"))
        see(button("Request void"))
        offersNoChange()
        goBackFrom(isDialog())
        openTab("Stock")
        see(spoken("Detergent"))
        offersNoChange()
        tap(button("Offline · 2 waiting to send"))
        see("Everything is sent by itself.")
        offersNoChange()
        val pressed = compose.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Role) and hasClickAction() and hasAnyAncestor(isDialog()))
        assertEquals("nothing in the sheet to press", 0, pressed.fetchSemanticsNodes().size)

        assertEquals(waiting, kept())
    }

    @Test
    fun f013_as5_3_sign_in_says_what_is_still_kept() {
        keep(3)
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        show { SignInScreen(signIn, reason = ErrorCode.PasswordReset) }

        see("The owner reset this password")
        see("3 records are still kept and will be sent.")
    }

    @Test
    fun f013_as5_3_enrolment_says_what_is_still_kept_until_it_is_sent() {
        keep(1)
        runBlocking { shop.container.forgetDevice(ErrorCode.Revoked) }
        val enrol = EnrolViewModel(shop.container).apply { typeInstead() }
        assertEquals(EnrolMode.Type, enrol.state.value.mode)
        show { EnrolScreen(enrol, reason = ErrorCode.Revoked) }

        see("The owner removed this device")
        val line = see("1 record is still kept and will be sent.")
        line.assertExists()
        runBlocking { shop.records.sent(kept().single()) }
        gone(SemanticsMatcher("says what is kept") { node -> node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.any { "still kept" in it.text } })
    }

    @Test
    fun f017_as2_1_an_update_keeps_the_enrolment_and_the_sign_in(): Unit = runBlocking {
        val server = shop.container.deviceStore.server.first()!!
        installed { app ->
            app.enrol(server, ENROLMENT)
            app.session.start(sessionOf(ANA))
            app.deviceStore.keepSession(app.session.active)
        }

        installed(ADDS_A_COLUMN) { app ->
            assertEquals(Screen.Locked(ANA), app.screen.first { it != Screen.Loading })
            assertEquals(server, app.deviceStore.server.first())
            assertEquals("phone-token", app.deviceStore.deviceToken())
            assertEquals("session-token", app.session.token)
            assertEquals(listOf("p1" to "phone-token"), app.records.enrolments().map { it.phoneId to it.token })
        }
    }

    @Test
    fun f017_as2_2_the_same_pin_opens_the_app_after_an_update(): Unit = runBlocking {
        installed { app -> assertEquals(ChosenPin.Kept, app.pins.choose("u1", "2580")) }

        installed(ADDS_A_COLUMN) { app ->
            assertEquals(TriedPin.Wrong(left = 4), app.pins.tryPin("u1", "0000"))
            assertEquals(TriedPin.Right, app.pins.tryPin("u1", "2580"))
        }
    }

    @Test
    fun f017_as2_3_after_an_update_what_waited_is_sent_once(): Unit = runBlocking {
        shop.answer("POST records/sale", TestShop.SALE)
        installed { app ->
            app.enrol(shop.container.deviceStore.server.first()!!, ENROLMENT)
            val here = app.records.enrolments().single()
            repeat(3) { app.records.wait(here, "a$it", content = """{"n":$it}""") }
        }

        installed(ADDS_A_COLUMN) { app ->
            assertEquals(listOf("a0", "a1", "a2"), app.records.records.first().map { it.made.key })
            repeat(2) { app.sendInBackground() }
            assertEquals(3, shop.count("POST records/sale"))
            assertEquals(0, app.records.records.first().size)
        }
    }

    /**
     * What [use] does in the app on this tablet, with all that it keeps where the last one kept it.
     * [upgrades] are what a newer version adds to the database.
     */
    private suspend fun installed(vararg upgrades: (SQLiteDatabase) -> Unit, use: suspend (AppContainer) -> Unit) {
        val running = SupervisorJob()
        val scope = CoroutineScope(running + Dispatchers.IO)
        val kept = { what: String -> PreferenceDataStoreFactory.create(scope = scope) { File(context.cacheDir, "$name-$what.preferences_pb") } }
        opened(*upgrades).use { db ->
            use(
                AppContainer(
                    DeviceStore(kept("device")),
                    DisplayStore(kept("display")),
                    db,
                    db,
                    PhotoFiles(File(context.cacheDir, "$name-photos"), KeystoreTokenCipher),
                    db,
                    PhotoFiles(File(context.cacheDir, "$name-service-photos"), KeystoreTokenCipher),
                    PhotoFiles(File(context.cacheDir, "$name-small-photos"), KeystoreTokenCipher),
                    SystemTabletClock(context),
                    KeystorePinKey,
                    UpdateStore(kept("update")),
                    UpdateDownload(File(context.cacheDir, "$name-update")),
                    FakePackages(),
                    FakeInstaller(),
                    scope = scope,
                ),
            )
            running.cancelAndJoin()
        }
    }

    private fun opened(vararg upgrades: (SQLiteDatabase) -> Unit) = ShopDb(context, "$name-$kills.db", upgrades = ShopDb.UPGRADES + upgrades).also { open += it }

    /** The next one opened finds what is on the disk at this moment, as after the app was killed. */
    private fun killed() {
        val from = context.getDatabasePath("$name-$kills.db")
        kills++
        val to = context.getDatabasePath("$name-$kills.db")
        listOf("", "-journal", "-wal").map { File("$from$it") to File("$to$it") }.filter { it.first.exists() }.forEach { (old, new) -> old.copyTo(new) }
    }

    private fun columnsOfRecords() = SQLiteDatabase.openDatabase(context.getDatabasePath("$name-$kills.db").path, null, SQLiteDatabase.OPEN_READONLY).use { db ->
        db.rawQuery("SELECT * FROM records LIMIT 0", null).use { it.columnNames.toList() }
    }

    private fun kept() = runBlocking { shop.records.records.first() }

    private fun keep(count: Int) = runBlocking {
        val here = shop.records.enrolments().last()
        repeat(count) { shop.records.wait(here, "kept-$it") }
    }

    /** No control's words, nor a swipe or a hidden action, would change or remove a record. */
    private fun offersNoChange() {
        compose.waitForIdle()
        val nodes = compose.onAllNodes(isRoot().not()).fetchSemanticsNodes()
        nodes.forEach { node ->
            assertTrue("a hidden action on ${node.config}", SemanticsActions.CustomActions !in node.config)
            if (SemanticsActions.OnClick !in node.config) return@forEach
            val words = node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.map { it.text } +
                node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
            assertTrue("$words offers a change", words.none { CHANGES.containsMatchIn(it) })
        }
    }

    private companion object {
        val ANA = Ref("u1", "Ana")
        val ENROLMENT = Enrolment("p1", "phone-token", "Counter 1", Ref("s1", "Main St"))
        val ADDS_A_COLUMN = { db: SQLiteDatabase -> db.execSQL("ALTER TABLE records ADD COLUMN note TEXT") }
        val CHANGES = Regex("""\b(delete|remove|edit|change|cancel|undo|discard|clear|send now|retry)\b""", RegexOption.IGNORE_CASE)
    }
}
