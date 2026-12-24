package app.wattlark.attendant.ui.lock

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.keyframes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.lock.PIN_LENGTH
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.RoundButton
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalMotionAllowed

private val KeySize = 72.dp
private const val SHAKE_MS = 240
private val rows = listOf(listOf(1, 2, 3), listOf(4, 5, 6), listOf(7, 8, 9))

/** Dots for what is typed, what is wrong with it, and the keys. No digit typed is ever shown. */
@Composable
fun PinPad(typed: Int, busy: Boolean, problem: PinProblem?, onDigit: (Int) -> Unit, onDelete: () -> Unit) {
    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Dots(if (busy) PIN_LENGTH else typed, problem)
        problem?.let { PinProblemText(it) }
        rows.forEach { digits -> Keys { digits.forEach { Key(it, onDigit) } } }
        Keys {
            Spacer(Modifier.size(KeySize))
            Key(0, onDigit)
            RoundButton(R.drawable.ic_backspace, stringResource(R.string.pin_delete), onDelete, drawn = KeySize, filled = false)
        }
    }
}

@Composable
fun PinProblemText(problem: PinProblem) = ProblemText(
    when (problem) {
        PinProblem.NotTheSame -> stringResource(R.string.pin_not_the_same)
        is PinProblem.Wrong ->
            if (problem.left == 0) stringResource(R.string.pin_too_many_wrong)
            else pluralStringResource(R.plurals.pin_wrong, problem.left, problem.left)
        PinProblem.NoPin -> stringResource(R.string.pin_none)
        PinProblem.TabletFull -> stringResource(R.string.pin_tablet_full)
    },
)

@Composable
private fun Keys(keys: @Composable () -> Unit) = Row(horizontalArrangement = Arrangement.spacedBy(20.dp)) { keys() }

@Composable
private fun Key(digit: Int, onDigit: (Int) -> Unit) {
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .size(KeySize)
            .clip(CircleShape)
            .background(AppColors.Control)
            .clickable(role = Role.Button) { onDigit(digit) },
    ) {
        Text("$digit", style = MaterialTheme.typography.headlineMedium)
    }
}

/** They shake after a wrong PIN, and only change colour where nothing may move. */
@Composable
private fun Dots(typed: Int, problem: PinProblem?) {
    val moves = LocalMotionAllowed.current
    val shift = remember { Animatable(0f) }
    LaunchedEffect(problem) {
        if (moves && problem is PinProblem.Wrong) shift.animateTo(
            0f,
            keyframes {
                durationMillis = SHAKE_MS
                listOf(-10f, 10f, -6f, 6f).forEachIndexed { step, to -> to at SHAKE_MS * (step + 1) / 5 }
            },
        )
    }
    val spoken = stringResource(R.string.pin_typed, typed, PIN_LENGTH)
    val color = if (problem is PinProblem.Wrong) AppColors.Problem else MaterialTheme.colorScheme.onSurface
    Row(
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier
            .graphicsLayer { translationX = shift.value * density }
            .semantics {
                contentDescription = spoken
                liveRegion = LiveRegionMode.Polite
            },
    ) {
        repeat(PIN_LENGTH) { place ->
            val ground = if (place < typed) Modifier.background(color, CircleShape) else Modifier.border(2.dp, color, CircleShape)
            Box(Modifier.size(16.dp).then(ground))
        }
    }
}
