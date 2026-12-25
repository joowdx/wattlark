package app.wattlark.attendant.records

import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.photos.KeptPhoto
import app.wattlark.attendant.photos.KeptServicePhoto
import app.wattlark.attendant.photos.PhotoList
import app.wattlark.attendant.photos.ServicePhotoList
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow

/** [RecordStore] and the lists of photos for unit tests; open another one on the same [Disk] to stop and start the app. */
class MemoryRecordStore(val disk: Disk = Disk()) : RecordStore, PhotoList, ServicePhotoList {
    class Disk {
        var full = false
        var clockWrites = 0
        internal var records = emptyList<KeptRecord>()
        internal var photos = emptyList<KeptPhoto>()
        internal var servicePhotos = emptyList<KeptServicePhoto>()
        internal var enrolments = emptyList<TabletEnrolment>()
        internal val next = mutableMapOf<Long, Long>()
        internal val clocks = sortedMapOf<Int, BootClock>()
        internal val cache = mutableMapOf<String, Cached>()
    }

    private val kept: MutableStateFlow<List<KeptRecord>>
    private val keptPhotos = MutableStateFlow(disk.photos)
    private val keptServicePhotos = MutableStateFlow(disk.servicePhotos)

    init {
        disk.full = false
        disk.records = disk.records.map { it.copy(state = RecordState.Waiting) }
        kept = MutableStateFlow(disk.records)
    }

    override val records: Flow<List<KeptRecord>> get() = kept

    override val photos: Flow<List<KeptPhoto>> get() = keptPhotos

    override val servicePhotos: Flow<List<KeptServicePhoto>> get() = keptServicePhotos

    override suspend fun enrol(phoneId: String, token: String, shop: Ref, server: ServerAddress): TabletEnrolment {
        write()
        val new = TabletEnrolment(disk.next.size + 1L, phoneId, token, shop, server)
        disk.enrolments += new
        disk.next[new.id] = 1
        return new
    }

    override suspend fun enrolments() = disk.enrolments

    override suspend fun forget(enrolment: TabletEnrolment): Boolean {
        val photos = disk.photos + disk.servicePhotos.map { it.photo }
        if (disk.records.any { it.enrolmentId == enrolment.id } || photos.any { it.enrolmentId == enrolment.id }) return false
        disk.enrolments = disk.enrolments.filterNot { it.id == enrolment.id }
        return true
    }

    override suspend fun add(
        enrolment: TabletEnrolment,
        record: NewRecord,
        state: RecordState,
        photo: String?,
        servicePhotos: SoldPhotos?,
    ): KeptRecord {
        write()
        val seq = disk.next.getValue(enrolment.id)
        disk.next[enrolment.id] = seq + 1
        fun listed(hash: String) = KeptPhoto(record.key, enrolment.id, hash, record.boot, record.elapsedMs)
        photo?.let { hash -> changePhotos { it + listed(hash) } }
        servicePhotos?.let { sold -> changeServicePhotos { all -> all + sold.sha256s.map { KeptServicePhoto(listed(it), sold.ofOrder) } } }
        return KeptRecord(enrolment.id, seq, state, record).also { new ->
            change { all -> (all + new).sortedWith(compareBy({ it.enrolmentId }, { it.seq })) }
        }
    }

    override suspend fun letWait(record: KeptRecord) = change { all ->
        all.map { if (it.made.key == record.made.key) it.copy(state = RecordState.Waiting) else it }
    }

    override suspend fun takeBack(record: KeptRecord): Boolean {
        val asking = disk.records.any { it.made.key == record.made.key && it.state == RecordState.Asking }
        if (!asking || disk.next[record.enrolmentId] != record.seq + 1) return false
        disk.next[record.enrolmentId] = record.seq
        sent(record)
        drop(record.made.key)
        changeServicePhotos { all -> all.filterNot { it.photo.key == record.made.key } }
        return true
    }

    override suspend fun sent(record: KeptRecord) = change { all -> all.filterNot { it.made.key == record.made.key } }

    override suspend fun drop(key: String) = changePhotos { all -> all.filterNot { it.key == key } }

    override suspend fun dropServicePhoto(photo: KeptPhoto) = changeServicePhotos { all -> all.filterNot { it.photo == photo } }

    override suspend fun clocks() = disk.clocks.values.toList()

    override suspend fun keepClock(clock: BootClock) {
        write()
        disk.clockWrites++
        disk.clocks[clock.boot] = clock
    }

    override suspend fun cached(name: String) = disk.cache[name]

    override suspend fun keep(name: String, answer: Cached) {
        write()
        disk.cache[name] = answer
    }

    override suspend fun dropCached(name: String) {
        disk.cache.remove(name)
    }

    override suspend fun clearCache() = disk.cache.clear()

    private fun change(edit: (List<KeptRecord>) -> List<KeptRecord>) {
        disk.records = edit(disk.records)
        kept.value = disk.records
    }

    private fun changePhotos(edit: (List<KeptPhoto>) -> List<KeptPhoto>) {
        disk.photos = edit(disk.photos)
        keptPhotos.value = disk.photos
    }

    private fun changeServicePhotos(edit: (List<KeptServicePhoto>) -> List<KeptServicePhoto>) {
        disk.servicePhotos = edit(disk.servicePhotos)
        keptServicePhotos.value = disk.servicePhotos
    }

    private fun write() {
        if (disk.full) throw NotSaved(null)
    }
}
