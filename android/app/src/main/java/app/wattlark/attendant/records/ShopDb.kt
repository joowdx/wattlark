package app.wattlark.attendant.records

import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.DatabaseErrorHandler
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteException
import android.database.sqlite.SQLiteOpenHelper
import androidx.annotation.VisibleForTesting
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.KeystoreTokenCipher
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.device.TokenCipher
import app.wattlark.attendant.device.open
import app.wattlark.attendant.device.seal
import app.wattlark.attendant.photos.KeptPhoto
import app.wattlark.attendant.photos.KeptServicePhoto
import app.wattlark.attendant.photos.PhotoList
import app.wattlark.attendant.photos.ServicePhotoList
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.io.File
import java.security.GeneralSecurityException

/** [RecordStore] and the lists of photos in the app's private storage: each write is on the disk when it returns (research R8). */
class ShopDb(
    context: Context,
    name: String = "shop.db",
    private val cipher: TokenCipher = KeystoreTokenCipher,
    upgrades: List<(SQLiteDatabase) -> Unit> = UPGRADES,
) : RecordStore, PhotoList, ServicePhotoList, AutoCloseable {
    private val helper = Helper(context, name, upgrades)
    private val lock = Mutex()
    private var opened = false
    private val kept = MutableStateFlow(Kept())

    override val records: Flow<List<KeptRecord>> = kept { it.records }

    override val photos: Flow<List<KeptPhoto>> = kept { it.photos }

    override val servicePhotos: Flow<List<KeptServicePhoto>> = kept { it.servicePhotos }

    override suspend fun enrol(phoneId: String, token: String, shop: Ref, server: ServerAddress) = write { db ->
        val id = db.insertOrThrow(
            "enrolments",
            null,
            ContentValues().apply {
                put("phone_id", phoneId)
                put("token", cipher.seal(token))
                put("shop_id", shop.id)
                put("shop_name", shop.name)
                put("host", server.host)
                put("port", server.port)
                put("pin", server.pin)
            },
        )
        TabletEnrolment(id, phoneId, token, shop, server)
    }

    override suspend fun enrolments() = read { db ->
        db.rows("SELECT id, phone_id, token, shop_id, shop_name, host, port, pin FROM enrolments ORDER BY id") {
            unsealed(it.getString(2))?.let { token ->
                TabletEnrolment(
                    id = it.getLong(0),
                    phoneId = it.getString(1),
                    token = token,
                    shop = Ref(it.getString(3), it.getString(4)),
                    server = ServerAddress(it.getString(5), it.getInt(6), it.getString(7)),
                )
            }
        }.filterNotNull()
    }

    override suspend fun forget(enrolment: TabletEnrolment) = write { db ->
        val id = enrolment.id.toString()
        val isEmpty = listOf("records", "photos", "service_photos").joinToString(" AND ") { "NOT EXISTS (SELECT 1 FROM $it WHERE enrolment_id = enrolments.id)" }
        db.delete("enrolments", "id = ? AND $isEmpty", arrayOf(id)) == 1
    }

    override suspend fun add(
        enrolment: TabletEnrolment,
        record: NewRecord,
        state: RecordState,
        photo: String?,
        servicePhotos: SoldPhotos?,
    ): KeptRecord {
        fun listed(hash: String) = KeptPhoto(record.key, enrolment.id, hash, record.boot, record.elapsedMs)
        val receipt = photo?.let(::listed)
        val services = servicePhotos?.run { sha256s.map { KeptServicePhoto(listed(it), ofOrder) } }.orEmpty()
        return write(after = { all, new -> all.with(new, receipt, services) }) { db ->
            val seq = db.nextSeq(enrolment.id)
            db.execSQL("UPDATE enrolments SET next_seq = next_seq + 1 WHERE id = ?", arrayOf(enrolment.id))
            db.insertOrThrow(
                "records",
                null,
                ContentValues().apply {
                    put("enrolment_id", enrolment.id)
                    put("seq", seq)
                    put("record_key", record.key)
                    put("state", state.name)
                    put("kind", record.kind.name)
                    put("sign_in_id", record.signInId)
                    put("attendant_id", record.attendant.id)
                    put("attendant_name", record.attendant.name)
                    put("boot", record.boot)
                    put("elapsed_ms", record.elapsedMs)
                    put("content", cipher.seal(record.content))
                },
            )
            receipt?.let(db::insert)
            services.forEach(db::insert)
            KeptRecord(enrolment.id, seq, state, record)
        }
    }

    override suspend fun letWait(record: KeptRecord) = write(
        after = { all, _ -> all.copy(records = all.records.map { if (it isSameAs record) it.copy(state = RecordState.Waiting) else it }) },
    ) { db ->
        db.execSQL("UPDATE records SET state = '${RecordState.Waiting.name}' WHERE $THIS_RECORD", record.id())
    }

    override suspend fun takeBack(record: KeptRecord) = write(
        after = { all, taken -> if (taken) all.without(record).withoutPhotosOf(record) else all },
    ) { db ->
        val last = db.nextSeq(record.enrolmentId) == record.seq + 1
        val taken = last && db.delete("records", "$THIS_RECORD AND state = '${RecordState.Asking.name}'", record.id()) == 1
        if (taken) {
            db.execSQL("UPDATE enrolments SET next_seq = ? WHERE id = ?", arrayOf(record.seq, record.enrolmentId))
            db.deletePhoto(record.made.key)
            db.execSQL("DELETE FROM service_photos WHERE record_key = ?", arrayOf(record.made.key))
        }
        taken
    }

    override suspend fun sent(record: KeptRecord) = write(
        after = { all, _ -> all.without(record) },
    ) { db ->
        db.delete("records", THIS_RECORD, record.id())
        Unit
    }

    override suspend fun drop(key: String) = write(after = { all, _ -> all.withoutPhoto(key) }) { it.deletePhoto(key) }

    override suspend fun dropServicePhoto(photo: KeptPhoto) = write(after = { all, _ -> all.withoutServicePhoto(photo) }) { db ->
        db.execSQL("DELETE FROM service_photos WHERE record_key = ? AND sha256 = ?", arrayOf(photo.key, photo.sha256))
    }

    override suspend fun clocks() = read { db ->
        db.rows("SELECT boot, server_ms, elapsed_ms FROM boots ORDER BY boot") {
            BootClock(it.getInt(0), it.getLong(1), it.getLong(2))
        }
    }

    override suspend fun keepClock(clock: BootClock) = write { db ->
        db.execSQL(
            "INSERT OR REPLACE INTO boots (boot, server_ms, elapsed_ms) VALUES (?, ?, ?)",
            arrayOf<Any>(clock.boot, clock.serverMs, clock.elapsedMs),
        )
    }

    override suspend fun cached(name: String) = read { db ->
        db.rows("SELECT length(json), through, received_ms FROM cache WHERE name = ?", name) {
            unsealed(db.answer(name, it.getInt(0)))?.let { json -> Cached(json, it.getLong(1), it.getLong(2)) }
        }.singleOrNull()
    }

    override suspend fun keep(name: String, answer: Cached) = write { db ->
        db.execSQL(
            "INSERT OR REPLACE INTO cache (name, json, through, received_ms) VALUES (?, ?, ?, ?)",
            arrayOf<Any>(name, cipher.seal(answer.json), answer.through, answer.receivedMs),
        )
    }

    override suspend fun dropCached(name: String) = write { db ->
        db.delete("cache", "name = ?", arrayOf(name))
        Unit
    }

    override suspend fun clearCache() = write { db ->
        db.delete("cache", null, null)
        Unit
    }

    override fun close() = helper.close()

    @VisibleForTesting
    fun allowNoMorePages() {
        val pages = setting("page_count")
        setting("max_page_count=$pages")
    }

    @VisibleForTesting
    fun setting(pragma: String): String = helper.writableDatabase.rows("PRAGMA $pragma") { it.getString(0) }.single()

    private fun <T> kept(part: (Kept) -> List<T>): Flow<List<T>> = flow {
        read { }
        emitAll(kept.map(part).distinctUntilChanged())
    }

    private suspend fun <T> read(block: (SQLiteDatabase) -> T): T = withContext(Dispatchers.IO) {
        lock.withLock { saving { block(ready()) } }
    }

    /** One transaction; [after] gives the lists as they then are, so that nothing has to be unsealed again. */
    private suspend fun <T> write(
        after: (Kept, T) -> Kept = { all, _ -> all },
        block: (SQLiteDatabase) -> T,
    ): T = withContext(Dispatchers.IO) {
        lock.withLock {
            saving { ready().inTransaction(block) }.also { kept.value = after(kept.value, it) }
        }
    }

    /** At the first use nobody waits for an answer any more, so every record is sent by itself. */
    private fun ready(): SQLiteDatabase {
        val db = helper.writableDatabase
        if (!opened) {
            db.execSQL("UPDATE records SET state = '${RecordState.Waiting.name}'")
            kept.value = Kept(db.keptRecords(), db.keptPhotos(), db.keptServicePhotos())
            opened = true
        }
        return db
    }

    private fun SQLiteDatabase.keptRecords() = rows(
        """SELECT enrolment_id, seq, state, record_key, kind, sign_in_id, attendant_id, attendant_name, boot,
            elapsed_ms, content FROM records ORDER BY enrolment_id, seq""",
    ) {
        KeptRecord(
            enrolmentId = it.getLong(0),
            seq = it.getLong(1),
            state = RecordState.valueOf(it.getString(2)),
            made = NewRecord(
                key = it.getString(3),
                kind = RecordKind.valueOf(it.getString(4)),
                signInId = it.getString(5),
                attendant = Ref(it.getString(6), it.getString(7)),
                boot = it.getInt(8),
                elapsedMs = it.getLong(9),
                // Still sent when its content is lost: the server then holds it for the owner.
                content = unsealed(it.getString(10)) ?: "{}",
            ),
        )
    }

    private fun SQLiteDatabase.keptPhotos() =
        rows("SELECT record_key, enrolment_id, sha256, boot, elapsed_ms FROM photos ORDER BY rowid") {
            KeptPhoto(it.getString(0), it.getLong(1), it.getString(2), it.getInt(3), it.getLong(4))
        }

    private fun SQLiteDatabase.keptServicePhotos() =
        rows("SELECT record_key, enrolment_id, sha256, boot, elapsed_ms, of_order FROM service_photos ORDER BY rowid") {
            KeptServicePhoto(KeptPhoto(it.getString(0), it.getLong(1), it.getString(2), it.getInt(3), it.getLong(4)), ofOrder = it.getInt(5) == 1)
        }

    private fun unsealed(sealed: String): String? = try {
        cipher.open(sealed)
    } catch (_: GeneralSecurityException) {
        null
    } catch (_: IllegalArgumentException) {
        null
    }

    private class Helper(context: Context, name: String, private val upgrades: List<(SQLiteDatabase) -> Unit>) :
        SQLiteOpenHelper(context.applicationContext, name, null, 1 + upgrades.size, KeepDamaged) {

        override fun onConfigure(db: SQLiteDatabase) {
            db.disableWriteAheadLogging()
            db.execSQL("PRAGMA synchronous = FULL")
            db.setForeignKeyConstraintsEnabled(true)
        }

        override fun onCreate(db: SQLiteDatabase) {
            SCHEMA.forEach(db::execSQL)
            upgrades.forEach { it(db) }
        }

        /** In one transaction: an update that stops half way leaves the file as it was. */
        override fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) =
            upgrades.subList(oldVersion - 1, newVersion - 1).forEach { it(db) }
    }

    /** Android's own handler deletes a damaged file, and with it sales that nobody else has. */
    private object KeepDamaged : DatabaseErrorHandler {
        override fun onCorruption(db: SQLiteDatabase) {
            val file = File(db.path)
            db.close()
            file.renameTo(File("${file.path}.damaged-${System.currentTimeMillis()}"))
        }
    }

    internal companion object {
        private const val THIS_RECORD = "enrolment_id = CAST(? AS INTEGER) AND seq = CAST(? AS INTEGER) AND record_key = ?"

        /**
         * The steps from version 1 of the file on, one for each later version. The file may hold records
         * that nobody else has: a step changes tables in place, and never drops or empties one.
         */
        val UPGRADES = listOf<(SQLiteDatabase) -> Unit>(
            { db ->
                db.execSQL(
                    """CREATE TABLE photos (
                        record_key TEXT PRIMARY KEY,
                        enrolment_id INTEGER NOT NULL REFERENCES enrolments (id),
                        sha256 TEXT NOT NULL,
                        boot INTEGER NOT NULL,
                        elapsed_ms INTEGER NOT NULL
                    )""",
                )
            },
            { db ->
                db.execSQL(
                    """CREATE TABLE service_photos (
                        record_key TEXT NOT NULL,
                        sha256 TEXT NOT NULL,
                        enrolment_id INTEGER NOT NULL REFERENCES enrolments (id),
                        boot INTEGER NOT NULL,
                        elapsed_ms INTEGER NOT NULL,
                        of_order INTEGER NOT NULL,
                        PRIMARY KEY (record_key, sha256)
                    )""",
                )
            },
        )

        /** Version 1. Never changed again: a change is a step in [UPGRADES]. */
        val SCHEMA = listOf(
            """CREATE TABLE enrolments (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                phone_id TEXT NOT NULL,
                token TEXT NOT NULL,
                shop_id TEXT NOT NULL,
                shop_name TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                pin TEXT NOT NULL,
                next_seq INTEGER NOT NULL DEFAULT 1
            )""",
            """CREATE TABLE records (
                enrolment_id INTEGER NOT NULL REFERENCES enrolments (id),
                seq INTEGER NOT NULL,
                record_key TEXT NOT NULL UNIQUE,
                state TEXT NOT NULL,
                kind TEXT NOT NULL,
                sign_in_id TEXT NOT NULL,
                attendant_id TEXT NOT NULL,
                attendant_name TEXT NOT NULL,
                boot INTEGER NOT NULL,
                elapsed_ms INTEGER NOT NULL,
                content TEXT NOT NULL,
                PRIMARY KEY (enrolment_id, seq)
            )""",
            "CREATE TABLE boots (boot INTEGER PRIMARY KEY, server_ms INTEGER NOT NULL, elapsed_ms INTEGER NOT NULL)",
            """CREATE TABLE cache (
                name TEXT PRIMARY KEY,
                json TEXT NOT NULL,
                through INTEGER NOT NULL,
                received_ms INTEGER NOT NULL
            )""",
        )
    }
}

private data class Kept(
    val records: List<KeptRecord> = emptyList(),
    val photos: List<KeptPhoto> = emptyList(),
    val servicePhotos: List<KeptServicePhoto> = emptyList(),
) {
    fun with(record: KeptRecord, photo: KeptPhoto?, services: List<KeptServicePhoto>) =
        Kept((records + record).sortedWith(compareBy({ it.enrolmentId }, { it.seq })), photos + listOfNotNull(photo), servicePhotos + services)

    fun without(record: KeptRecord) = copy(records = records.filterNot { it isSameAs record })

    fun withoutPhoto(key: String) = copy(photos = photos.filterNot { it.key == key })

    fun withoutServicePhoto(photo: KeptPhoto) = copy(servicePhotos = servicePhotos.filterNot { it.photo == photo })

    fun withoutPhotosOf(record: KeptRecord) =
        withoutPhoto(record.made.key).copy(servicePhotos = servicePhotos.filterNot { it.photo.key == record.made.key })
}

private fun SQLiteDatabase.insert(photo: KeptPhoto) = execSQL(
    "INSERT INTO photos (record_key, enrolment_id, sha256, boot, elapsed_ms) VALUES (?, ?, ?, ?, ?)",
    arrayOf<Any>(photo.key, photo.enrolmentId, photo.sha256, photo.boot, photo.elapsedMs),
)

private fun SQLiteDatabase.insert(of: KeptServicePhoto) = with(of.photo) {
    execSQL(
        "INSERT INTO service_photos (record_key, sha256, enrolment_id, boot, elapsed_ms, of_order) VALUES (?, ?, ?, ?, ?, ?)",
        arrayOf<Any>(key, sha256, enrolmentId, boot, elapsedMs, if (of.ofOrder) 1 else 0),
    )
}

private fun SQLiteDatabase.deletePhoto(key: String) = execSQL("DELETE FROM photos WHERE record_key = ?", arrayOf(key))

private infix fun KeptRecord.isSameAs(other: KeptRecord) = made.key == other.made.key

private fun KeptRecord.id() = arrayOf(enrolmentId.toString(), seq.toString(), made.key)

private fun SQLiteDatabase.nextSeq(enrolmentId: Long): Long =
    rows("SELECT next_seq FROM enrolments WHERE id = CAST(? AS INTEGER)", enrolmentId.toString()) { it.getLong(0) }.single()

/** A month of released orders is more than the 2 MB that Android reads of a row at once. */
private fun SQLiteDatabase.answer(name: String, length: Int): String = (1..length step PIECE).joinToString("") { from ->
    rows("SELECT substr(json, $from, $PIECE) FROM cache WHERE name = ?", name) { it.getString(0) }.single()
}

private const val PIECE = 500_000

private fun <T> SQLiteDatabase.rows(sql: String, vararg args: String, read: (Cursor) -> T): List<T> =
    rawQuery(sql, args).use { cursor -> buildList { while (cursor.moveToNext()) add(read(cursor)) } }

private fun <T> SQLiteDatabase.inTransaction(block: (SQLiteDatabase) -> T): T {
    beginTransaction()
    try {
        return block(this).also { setTransactionSuccessful() }
    } finally {
        endTransaction()
    }
}

private fun <T> saving(block: () -> T): T = try {
    block()
} catch (e: SQLiteException) {
    throw NotSaved(e)
}
