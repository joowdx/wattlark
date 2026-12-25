package app.wattlark.attendant

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ui.components.MOVING_TAG
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.signin.WALL
import app.wattlark.attendant.ui.signin.WALL_MACHINE
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Sign-in looks as it does on the website (011 AS4-8, AS4-9). */
class SignInLookTest : ScreenTest() {
    @Test
    fun f011_as4_8_the_washer_and_the_dryer_are_whole_on_a_tablet() = assertWhole(TABLET)

    @Test
    fun f011_as4_8_the_washer_and_the_dryer_are_whole_on_a_tablet_on_its_side() = assertWhole(ON_ITS_SIDE)

    @Test
    fun f011_as4_8_the_washer_and_the_dryer_are_whole_on_the_smallest_screen() = assertWhole(SMALLEST)

    @Test
    fun f011_as4_8_the_machines_are_at_work() {
        signInAt(TABLET, motion = true)
        assertEquals(2, nodes(MOVING_TAG).size)
    }

    @Test
    fun f011_as4_8_the_machines_are_still_without_animations() {
        signInAt(TABLET, motion = false)
        assertEquals(2, nodes(WALL_MACHINE).size)
        assertEquals(0, nodes(MOVING_TAG).size)
    }

    @Test
    fun f011_as4_9_the_form_is_in_the_middle_of_a_tablet_under_the_wall() {
        signInAt(TABLET)
        val field = edges(see(field("Username")).fetchSemanticsNode())
        val screen = edges(nodes("screen").single())

        assertTrue("under the wall", field.top >= edges(nodes(WALL).single()).bottom)
        assertTrue("not across the tablet: ${field.width}", field.width <= px(440f))
        assertEquals("in the middle", screen.center.x, field.center.x, 2f)
    }

    @Test
    fun f011_as4_9_the_form_is_beside_the_wall_on_a_tablet_on_its_side() {
        signInAt(ON_ITS_SIDE)
        val field = edges(see(field("Username")).fetchSemanticsNode())

        assertTrue("beside the wall", field.left >= edges(nodes(WALL).single()).right)
        assertTrue("not across the tablet: ${field.width}", field.width <= px(440f))
    }

    @Test
    fun f011_as4_9_adding_the_device_is_in_the_middle_of_a_tablet_too() {
        val enrol = EnrolViewModel(shop.container).apply { typeInstead() }
        showAt(TABLET) { EnrolScreen(enrol, reason = null) }
        val field = edges(see(field("Server address")).fetchSemanticsNode())

        assertTrue("not across the tablet: ${field.width}", field.width <= px(440f))
        assertEquals("in the middle", edges(nodes("screen").single()).center.x, field.center.x, 2f)
    }

    private fun assertWhole(size: DpSize) {
        signInAt(size)
        val wall = edges(nodes(WALL).single())
        val machines = nodes(WALL_MACHINE).map(::edges)
        assertEquals(2, machines.size)
        machines.forEach {
            assertTrue("$it is large", it.width >= px(80f))
            assertTrue("$it is in $wall", it.left >= wall.left && it.right <= wall.right && it.top >= wall.top && it.bottom <= wall.bottom)
        }
    }

    private fun signInAt(size: DpSize, motion: Boolean = false) {
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        // What moves for ever would keep the test waiting for it.
        compose.mainClock.autoAdvance = !motion
        showAt(size) { CompositionLocalProvider(LocalMotionAllowed provides motion) { SignInScreen(signIn, reason = null) } }
        compose.mainClock.advanceTimeByFrame()
    }

    private fun nodes(tag: String) = compose.onAllNodes(hasTestTag(tag), useUnmergedTree = true).fetchSemanticsNodes()

    /** Also of what is slanted or cut off. */
    private fun edges(node: SemanticsNode): Rect {
        val place: LayoutCoordinates = node.layoutInfo.coordinates
        return place.findRootCoordinates().localBoundingBoxOf(place, clipBounds = false)
    }

    private fun px(dp: Float) = with(density) { dp.dp.toPx() } + 1f

    private companion object {
        val TABLET = DpSize(601.dp, 1006.dp)
        val ON_ITS_SIDE = DpSize(1006.dp, 601.dp)
        val SMALLEST = DpSize(360.dp, 720.dp)
    }
}
