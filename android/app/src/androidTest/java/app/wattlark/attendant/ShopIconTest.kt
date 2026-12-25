package app.wattlark.attendant

import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.IconBackground
import app.wattlark.attendant.api.ShopIcon
import app.wattlark.attendant.ui.components.SHOP_MARK
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.pay.PAYMENT_CARD
import app.wattlark.attendant.ui.pay.PAYMENT_CODE
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.theme.AppColors
import java.io.ByteArrayOutputStream
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** The shop's icon where a customer or an attendant reads its name (020 US4, contracts/web-ui.md "Attendant app"). */
@RunWith(AndroidJUnit4::class)
class ShopIconTest : ScreenTest() {
    @Before
    fun codes() = shop.answer("GET payment-methods", TestShop.CODED_METHODS)

    @Test
    fun f020_as4_1_the_payment_card_has_the_icon_whole_on_each_background() {
        showHome()
        payBy("BPI")
        see(spoken("Code for"))

        val shown = mapOf(IconBackground.White to Color.White, IconBackground.Black to Color.Black, IconBackground.Transparent to Color.White)
        shown.forEach { (picked, behind) ->
            shop.hasIcon(picked, logo())
            mark()
            compose.waitUntil(WAIT_MS) { pixels().at(0.035f, 0.5f) == behind }
            val pixels = pixels()
            assertEquals("above the picture on $picked", behind, pixels.at(0.5f, 0.15f))
            assertEquals("below the picture on $picked", behind, pixels.at(0.5f, 0.85f))
            listOf(0.1f, 0.5f, 0.9f).forEach { assertTrue("the picture at $it on $picked", pixels.at(it, 0.5f).isRed()) }
            assertEquals("the corners are round on $picked", Color.White, pixels[0, 0])
        }
        see(spoken("Code for ₱ 15.00, BPI, InstaPay QR, MA*** S."))
        assertSilent()
    }

    @Test
    fun f020_as4_1_the_icon_is_above_the_name_and_the_code_is_as_large_as_without_it() {
        val (code, card) = paidByCodeAt(DpSize(800.dp, 1200.dp))

        shop.hasIcon(IconBackground.Black, logo())
        mark().assertIsDisplayed()

        assertSame("the mark", 56.dp, bounds(MARK).width)
        assertSame("the mark", 56.dp, bounds(MARK).height)
        assertTrue("above the name", bounds(MARK).bottom <= bounds(NAME).top)
        assertSame("in the middle", bounds(CARD).middle, bounds(MARK).middle)
        assertSame("the code", code.width, bounds(CODE).width)
        assertSame("the code", code.height, bounds(CODE).height)
        assertTrue("the card is taller", bounds(CARD).height >= card.height + 56.dp)
    }

    @Test
    fun f020_as4_1_without_room_above_the_icon_is_beside_the_name_and_nothing_moves_down() {
        val (code, card) = paidByCodeAt(DpSize(1000.dp, 600.dp))
        val amount = bounds(AMOUNT)

        shop.hasIcon(IconBackground.Black, logo())
        mark().assertIsDisplayed()

        assertBesideTheName(code)
        assertSame("the card", card.height, bounds(CARD).height)
        assertSame("the amount", amount.top, bounds(AMOUNT).top)
    }

    @Test
    fun f020_as4_1_the_code_keeps_its_size_on_the_smallest_screen_with_the_largest_text() {
        val (code, _) = paidByCodeAt(DpSize(360.dp, 720.dp), fontScale = 2f)

        shop.hasIcon(IconBackground.Black, logo())
        mark().assertIsDisplayed()

        assertBesideTheName(code)
        val name = layoutOf(NAME)
        assertEquals("the name is in one line", 1, name.lineCount)
        assertTrue("the name is whole", name.size.width >= name.getLineRight(0) - name.getLineLeft(0))
    }

    @Test
    fun f020_as4_2_sign_in_has_the_icon_beside_the_shops_name() {
        shop.hasIcon(IconBackground.Transparent, logo())
        showSignIn()

        assertMarkBeside(hasText("Main St"), 64.dp)
        see(hasText("Counter 1"))
        assertTrue("Wattlark is at the foot", bounds(hasText("Wattlark")).top > bounds(field("Password")).bottom)
        assertTrue("the dark of the app is behind it", pixels().at(0.035f, 0.5f).luminance() < 0.5f)
        assertTrue("the picture", pixels().at(0.5f, 0.5f).isRed())
        assertSilent()
    }

    /** All the way from the server: nothing is on the tablet yet. */
    @Test
    fun f020_as4_2_the_account_sheet_has_the_icon_that_came_with_the_price_list() {
        shop.hasIconInPriceList(ShopIcon("v1", IconBackground.Black))
        shop.answerPicture("GET shop-icon/v1", logo(), type = "image/webp")
        showHome()
        openTab("Stock")
        tap(spoken("Account, Ana"))

        assertMarkBeside(hasText("Counter 1 · Main St"), 40.dp)
        assertEquals(Color.Black, pixels().at(0.035f, 0.5f))
        assertSilent()
        assertEquals(1, shop.count("GET shop-icon/v1"))
    }

    @Test
    fun f020_as4_6_an_icon_that_cannot_be_read_changes_nothing_on_the_payment_card() {
        shop.hasIcon(IconBackground.Black, UNREADABLE)
        val (code, card) = paidByCodeAt(DpSize(800.dp, 1200.dp))
        noMark()

        runBlocking { shop.container.shopIcons.follow(null) }
        noMark()

        assertEquals(card, bounds(CARD))
        assertEquals(code, bounds(CODE))
    }

    @Test
    fun f020_as4_6_an_icon_that_cannot_be_read_changes_nothing_at_sign_in() {
        shop.hasIcon(IconBackground.Black, UNREADABLE)
        assertSignInWithWattlark()
    }

    @Test
    fun f020_as4_6_sign_in_without_an_icon_has_wattlarks_mark() = assertSignInWithWattlark()

    @Test
    fun f020_as4_6_the_account_sheet_without_an_icon_is_as_today() {
        showHome()
        openTab("Stock")
        tap(spoken("Account, Ana"))

        see(hasText("Counter 1 · Main St"))
        noMark()
    }

    private fun assertSignInWithWattlark() {
        showSignIn()
        see(hasText("Main St · Counter 1"))
        noMark()
        assertTrue("Wattlark is at the top", bounds(hasText("Wattlark")).bottom <= bounds(hasText("Sign in to start selling.")).top)
    }

    private fun showSignIn() {
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        // The window of a test is not dark by itself, as the app's is.
        show { Box(Modifier.background(AppColors.Background)) { SignInScreen(signIn, reason = null) } }
    }

    /** The edges of the code and of its card, on a screen of [size]. */
    private fun paidByCodeAt(size: DpSize, fontScale: Float = 1f): Pair<DpRect, DpRect> {
        showAt(size, fontScale) { HomeScreen(shop.container) }
        payBy("BPI")
        see(spoken("Code for"))
        return bounds(CODE) to bounds(CARD)
    }

    private fun assertBesideTheName(code: DpRect) {
        assertSame("the mark", 56.dp, bounds(MARK).width)
        assertTrue("beside the name", bounds(MARK).right <= bounds(NAME).left)
        assertTrue("clear of the kind of code", bounds(MARK).right + 20.dp <= bounds(KIND).left)
        assertTrue("in the card", bounds(MARK).left >= bounds(CARD).left)
        assertTrue("above the code", bounds(MARK).bottom <= bounds(CODE).top)
        assertSame("the code", code.width, bounds(CODE).width)
        assertSame("the code", code.height, bounds(CODE).height)
    }

    private fun assertMarkBeside(name: SemanticsMatcher, side: Dp) {
        mark().assertIsDisplayed()
        assertSame("the mark", side, bounds(MARK).width)
        assertSame("the mark", side, bounds(MARK).height)
        assertTrue("beside the name", bounds(MARK).right <= bounds(name).left)
    }

    /** Also within what is read as one, such as the payment card. */
    private fun mark(): SemanticsNodeInteraction {
        compose.waitUntil(WAIT_MS) { compose.onAllNodes(MARK, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty() }
        return compose.onNode(MARK, useUnmergedTree = true)
    }

    /** The name beside it is what is read out (FR-020). */
    private fun assertSilent() {
        val config = mark().fetchSemanticsNode().config
        assertFalse(SemanticsProperties.ContentDescription in config || SemanticsProperties.Role in config)
    }

    private fun noMark() {
        compose.waitForIdle()
        compose.onAllNodes(MARK, useUnmergedTree = true).assertCountEquals(0)
    }

    private fun assertSame(what: String, expected: Dp, found: Dp) =
        assertTrue("$what: $found instead of $expected", abs((found - expected).value) < 1f)

    private fun bounds(matcher: SemanticsMatcher) = compose.onNode(matcher, useUnmergedTree = true).getUnclippedBoundsInRoot()

    private val DpRect.middle get() = (left + right) / 2

    private fun pixels() = mark().captureToImage().toPixelMap()

    /** At parts of the width and the height. */
    private fun PixelMap.at(x: Float, y: Float) = this[(width * x).roundToInt(), (height * y).roundToInt()]

    private fun Color.isRed() = red > 0.8f && green < 0.2f && blue < 0.2f

    private companion object {
        val MARK = hasTestTag(SHOP_MARK)
        val CARD = hasTestTag(PAYMENT_CARD)
        val CODE = hasTestTag(PAYMENT_CODE)
        val NAME = hasText("Main St") and hasAnyAncestor(CARD)
        val KIND = hasText("InstaPay QR") and hasAnyAncestor(CARD)
        val AMOUNT = hasText("₱ 15.00") and hasAnyAncestor(CARD)
        val UNREADABLE = byteArrayOf(0x52, 0x49, 0x46, 0x46, 1, 2, 3)

        /** Red, twice as wide as it is high. */
        @Suppress("DEPRECATION") // WEBP_LOSSLESS needs Android 11.
        fun logo(): ByteArray = ByteArrayOutputStream().also { out ->
            Bitmap.createBitmap(200, 100, Bitmap.Config.ARGB_8888).apply { eraseColor(android.graphics.Color.RED) }
                .compress(Bitmap.CompressFormat.WEBP, 100, out)
        }.toByteArray()
    }
}
