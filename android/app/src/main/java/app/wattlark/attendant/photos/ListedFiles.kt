package app.wattlark.attendant.photos

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

/** The files of one kind of photo, used one call at a time; [listed] names those that belong to a record. */
internal class ListedFiles(
    private val files: PhotoFiles,
    private val disk: CoroutineDispatcher,
    private val listed: suspend () -> List<String>,
) {
    private val turn = Mutex()
    private var opened = false

    /** At the first use, a picture without a sale is left from an app that was closed before the sale was kept. */
    suspend fun <T> use(block: PhotoFiles.() -> T): T = withContext(disk) {
        turn.withLock {
            if (!opened) {
                (files.keys - listed().toSet()).forEach(files::erase)
                opened = true
            }
            files.block()
        }
    }
}
