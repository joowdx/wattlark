package app.wattlark.attendant.ui.camera

import androidx.annotation.StringRes
import app.wattlark.attendant.photos.ServicePhoto

/** The single item that the camera is open for. */
data class InCamera(
    /** "Helmet cleaning 2". */
    val label: String,
    val taken: List<ServicePhoto>,
    val canTake: Boolean,
    @get:StringRes val back: Int,
    /** Another item of its package follows. */
    val another: Boolean = false,
    /** Null when Back is the only way on without a photo. */
    val without: WithoutPhoto? = null,
)

/** The way on while no photo is taken. */
enum class WithoutPhoto { Skip, CameraDoesNotWork }

/** What the camera does with its pictures. */
interface PhotoTaking {
    fun taken(jpeg: ByteArray)

    /** With the photos that were taken, or without one where it is not needed. */
    fun goOn()

    fun cameraDoesNotWork()

    fun back()
}
