package app.wattlark.attendant.photos

import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.NotSaved
import kotlin.time.Duration.Companion.days
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map

/** The tablet's copies of photos of what was sold, until the server has them or needs them no more (021 research R16). */
class ServicePhotoStore(
    files: PhotoFiles,
    private val list: ServicePhotoList,
    private val clock: MadeClock,
    disk: CoroutineDispatcher = Dispatchers.IO,
) : UnsentPhotos {
    private val files = ListedFiles(files, disk) { list.servicePhotos.first().map { it.photo.file } }

    override val kept: Flow<List<KeptPhoto>> = list.servicePhotos.map { all -> all.map { it.photo } }

    /** Written before the sale of record [key], which then lists them. False, and none is left, when there is no room for all. */
    suspend fun keep(key: String, photos: List<ServicePhoto>): Boolean =
        files.use { photos.all { write(fileOf(key, it.sha256), it.jpeg) } }.also { if (!it) forget(key, photos) }

    /** For photos that no record lists. */
    suspend fun forget(key: String, photos: List<ServicePhoto>) = files.use { photos.forEach { erase(fileOf(key, it.sha256)) } }

    override suspend fun read(photo: KeptPhoto): ByteArray? = files.use { read(photo.file) }

    override suspend fun erase(photo: KeptPhoto) {
        files.use { erase(photo.file) }
        try {
            list.dropServicePhoto(photo)
        } catch (_: NotSaved) {
            // The picture is gone; its line goes with the next try.
        }
    }

    override suspend fun eraseOld() = list.servicePhotos.first()
        .filter { it.photo.isOlderThan(if (it.ofOrder) LONGEST_KEPT else LONGEST_KEPT_WITHOUT_ORDER, clock) }
        .forEach { erase(it.photo) }

    private val KeptPhoto.file get() = fileOf(key, sha256)

    private fun fileOf(key: String, sha256: String) = "$key-$sha256"

    private companion object {
        val LONGEST_KEPT = 90.days
        val LONGEST_KEPT_WITHOUT_ORDER = 30.days
    }
}
