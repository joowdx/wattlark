package app.wattlark.attendant.shop

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ShopIcon
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.KeptIcon
import app.wattlark.attendant.records.ShopCache
import java.util.Base64
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import okhttp3.ResponseBody

/** The shop's own icon, kept on the tablet and brought up to date by each price list (020 research R11). */
class ShopIcons(private val cache: ShopCache, private val ask: suspend (version: String) -> ApiResult<ResponseBody>) {
    /** Two price lists at once ask for one picture. */
    private val turn = Mutex()

    /** Null without an icon. */
    val icon: Flow<KeptIcon?> = cache.watch(Answer.Icon).map { it?.value }

    /** The shop now has [icon]. When its picture does not come, the old one stays until the next price list. */
    suspend fun follow(icon: ShopIcon?) = turn.withLock {
        val last = cache.last(Answer.Icon)
        if (icon == null) {
            last?.let { cache.drop(Answer.Icon, it) }
            return@withLock
        }
        val picture = last?.value?.takeIf { it.version == icon.version }?.picture ?: pictureOf(icon.version) ?: return@withLock
        val new = KeptIcon(icon.version, icon.background, picture)
        if (new != last?.value) cache.keep(Answer.Icon, ApiResult.Ok(new))
    }

    private suspend fun pictureOf(version: String): String? =
        (ask(version) as? ApiResult.Ok)?.let { Base64.getEncoder().encodeToString(it.value.bytes()) }
}
