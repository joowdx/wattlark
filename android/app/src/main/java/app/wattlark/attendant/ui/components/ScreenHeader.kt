package app.wattlark.attendant.ui.components

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HEADER_ALPHA
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import app.wattlark.attendant.ui.theme.MOTION_MS

/** The screen margin of contracts/app-ui.md. */
val ScreenMargin = 16.dp

private val FadeHeight = 300.dp
private const val LARGE_FONT = 1.5f

/** From 150 % font size the layouts change (contracts/app-ui.md "Motion and accessibility"). */
@Composable
fun largeFont(): Boolean = LocalDensity.current.fontScale >= LARGE_FONT

/** Below the status bar; the colour behind it still reaches the top edge. */
@Composable
fun Modifier.topInset(): Modifier = windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top))

/** Clear of the sides, the navigation bar and the keyboard; nothing more where a parent already is. */
@Composable
fun Modifier.sideAndBottomInset(): Modifier =
    windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom))

/**
 * The header's colour, fading over 300 dp behind whatever follows, so it scrolls with the screen.
 * [bleed] widens it past the content's own margin.
 */
@Composable
fun Modifier.headerFade(color: Color, bleed: Dp = 0.dp): Modifier {
    val motion = LocalMotionAllowed.current
    val shown by animateColorAsState(color, if (motion) tween(MOTION_MS) else snap(), label = "header")
    return drawBehind {
        val height = FadeHeight.toPx()
        drawRect(
            Brush.verticalGradient(listOf(shown.copy(alpha = HEADER_ALPHA), shown.copy(alpha = 0f)), endY = height),
            topLeft = Offset(-bleed.toPx(), 0f),
            size = Size(size.width + 2 * bleed.toPx(), height),
        )
    }
}

/** The title of a screen, after the avatar on Sell and Stock. */
@Composable
fun ScreenHeader(title: String, modifier: Modifier = Modifier, account: Account? = null) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        modifier = modifier.fillMaxWidth().padding(top = 22.dp, bottom = 6.dp),
    ) {
        account?.let { Avatar(it) }
        Text(title, style = MaterialTheme.typography.headlineLarge, modifier = Modifier.semantics { heading() })
    }
}

/** The top of a full screen that opened over the tabs: a way back, read as [spoken], and its title. */
@Composable
fun BackBar(title: String, spoken: String, onBack: () -> Unit) {
    Box(contentAlignment = Alignment.Center, modifier = Modifier.fillMaxWidth().padding(8.dp)) {
        RoundButton(R.drawable.ic_down, spoken, onBack, Modifier.align(Alignment.CenterStart), filled = false)
        Text(
            title,
            style = MaterialTheme.typography.titleSmall,
            textAlign = TextAlign.Center,
            modifier = Modifier.padding(horizontal = 52.dp).semantics { heading() },
        )
    }
}

/** The top of a page with a list of its own: Settings and App update. */
@Composable
fun PageHead(title: String, spoken: String, onBack: () -> Unit) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        modifier = Modifier.fillMaxWidth().padding(start = 8.dp, top = 14.dp, end = ScreenMargin, bottom = 6.dp),
    ) {
        WayBack(spoken, onBack = onBack)
        Text(title, style = MaterialTheme.typography.titleLarge, modifier = Modifier.semantics { heading() })
    }
}

/** For a screen in place of another one: Back, on the screen and of the tablet, does [onBack]. */
@Composable
fun WayBack(spoken: String, modifier: Modifier = Modifier, enabled: Boolean = true, onBack: () -> Unit) {
    BackHandler { if (enabled) onBack() }
    RoundButton(R.drawable.ic_back, spoken, onBack, modifier, enabled = enabled)
}

/** Who is signed in, whether an update waits, and what opens their account sheet. */
class Account(val name: String, val updateReady: Boolean, val onOpen: () -> Unit)

@Composable
private fun Avatar(account: Account) {
    val spoken = stringResource(R.string.account_open, account.name)
    val interactions = remember { MutableInteractionSource() }
    Box(
        contentAlignment = Alignment.CenterStart,
        modifier = Modifier
            .size(48.dp)
            .clickable(interactions, indication = null, role = Role.Button, onClick = account.onOpen)
            .semantics { contentDescription = spoken },
    ) {
        Box(
            contentAlignment = Alignment.Center,
            modifier = Modifier
                .size(36.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.primary)
                .indication(interactions, ripple()),
        ) {
            Text(
                account.name.take(1).uppercase(),
                style = MaterialTheme.typography.titleSmall,
                color = MaterialTheme.colorScheme.onPrimary,
                softWrap = false,
                modifier = Modifier.clearAndSetSemantics {},
            )
        }
        if (account.updateReady) DotOnAvatar(Modifier.align(Alignment.TopStart))
    }
}

/** At the top right of the 36 dp circle, on a ring that sets it off. */
@Composable
private fun DotOnAvatar(modifier: Modifier) = Box(
    contentAlignment = Alignment.Center,
    modifier = modifier.offset(x = 24.dp, y = 5.dp).size(13.dp).background(AppColors.Background, CircleShape),
) { ReadyDot(side = 9.dp) }
