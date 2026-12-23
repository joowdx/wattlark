package app.wattlark.attendant.ui.theme

import android.animation.ValueAnimator
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.lifecycle.compose.LifecycleResumeEffect

/** False when animations are removed in the phone's settings: nothing moves (AS8-7). */
val LocalMotionAllowed = staticCompositionLocalOf { true }

const val MOTION_MS = 200

/** The phone's setting, read again each time the app comes to the front. */
@Composable
fun rememberMotionAllowed(): Boolean {
    var allowed by remember { mutableStateOf(ValueAnimator.areAnimatorsEnabled()) }
    LifecycleResumeEffect(Unit) {
        allowed = ValueAnimator.areAnimatorsEnabled()
        onPauseOrDispose {}
    }
    return allowed
}

/** A pressed card shrinks to 96 %. */
@Composable
fun Modifier.pressEffect(interactions: InteractionSource): Modifier {
    val pressed by interactions.collectIsPressedAsState()
    val moves = LocalMotionAllowed.current
    val scale by animateFloatAsState(if (pressed && moves) 0.96f else 1f, if (moves) tween(120) else snap(), label = "press")
    return graphicsLayer {
        scaleX = scale
        scaleY = scale
    }
}
