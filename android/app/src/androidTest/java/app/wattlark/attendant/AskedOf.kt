package app.wattlark.attendant

import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.core.app.ActivityOptionsCompat

/** Notes in [asked] what the screen asks of the tablet, and gives [answer]; without one it never answers. */
class AskedOf(private val asked: MutableList<Any?>, private val answer: Any? = null) : ActivityResultRegistryOwner {
    override val activityResultRegistry = object : ActivityResultRegistry() {
        override fun <I, O> onLaunch(requestCode: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
            asked += input
            @Suppress("UNCHECKED_CAST")
            if (answer != null) dispatchResult(requestCode, answer as O)
        }
    }
}
