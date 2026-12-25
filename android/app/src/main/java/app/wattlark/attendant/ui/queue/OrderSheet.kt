package app.wattlark.attendant.ui.queue

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.FlowRowScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.queue.Bag
import app.wattlark.attendant.queue.OrderPart
import app.wattlark.attendant.queue.RunNow
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.bags
import app.wattlark.attendant.queue.boughtTogether
import app.wattlark.attendant.queue.canChangePhotos
import app.wattlark.attendant.queue.nameApart
import app.wattlark.attendant.queue.nameOf
import app.wattlark.attendant.queue.onesOf
import app.wattlark.attendant.queue.orderPart
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.PhotoChange
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.PillButton
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SoldPhotos
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.sale.LONGEST_NAME
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.sale.usedReferenceText
import app.wattlark.attendant.ui.shift.VoidRequestSheet
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.PriceListPictures

/** What is open over the queue; nothing when its order left. */
@Composable
fun QueueSheets(state: QueueScreenState, states: MachineStates, nowMs: Long, shop: Shop, viewModel: QueueViewModel) {
    val order = state.open ?: return
    val problem = state.problem?.let { queueProblemText(it, nowMs, shop) }
    val back = { viewModel.show(QueueSheet.Steps(order.which)) }
    when (val sheet = state.sheet) {
        is QueueSheet.Steps -> OrderSheet(order, state.mayAskVoid(order), state.busy, problem, nowMs, shop, state.pictures, viewModel)
        is QueueSheet.WhichOne -> WhichOne(order, viewModel)
        is QueueSheet.PickMachine -> MachinePicker(sheet, order.label, state, states, problem, viewModel)
        is QueueSheet.NotDone -> WhyNotDone(order.order.nameApart(sheet.run), state.busy, problem, viewModel::notDone, back)
        is QueueSheet.Packing -> PackedSheet(sheet, order, state, states, problem, viewModel)
        is QueueSheet.Rename -> NameSheet(order, state.busy, problem, viewModel::rename, back)
        is QueueSheet.Release -> ReleaseSheet(order, state.busy, problem, viewModel::releaseEarly, back)
        is QueueSheet.PutBack -> PutBackSheet(state.busy, problem, viewModel::putBack, back)
        is QueueSheet.Void -> VoidRequestSheet(stringResource(R.string.order_void_message), state.busy, problem, viewModel::requestVoid, back)
        // In place of the tabs, not over the queue.
        is QueueSheet.Payment, null -> Unit
    }
}

/** One order: where its clothes are and what can be done next, the next step first. */
@Composable
private fun OrderSheet(
    order: ShownOrder,
    mayAskVoid: Boolean,
    busy: Boolean,
    problem: String?,
    nowMs: Long,
    shop: Shop,
    pictures: PriceListPictures,
    viewModel: QueueViewModel,
) = AppSheet(viewModel::close) {
    val enabled = !busy
    val released = order.now.stage == Stage.Released
    Column(
        verticalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin),
    ) {
        Head(order, enabled, onRename = { viewModel.show(QueueSheet.Rename(order.which)) })
        problem?.let { ProblemText(it) }
        Column {
            if (released) Text(stringResource(Stage.Released.label), style = MaterialTheme.typography.titleSmall) else PartsNow(order, nowMs, shop.timeZone)
            moneyLines(order, shop.currency).forEach { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
        }
        BoughtItems(order, pictures, viewModel.photos)
        order.now.runs.filter { order.loadOf(it)?.again == true }
            .forEach { StartedAgain(it, enabled, viewModel) }
        if (released) {
            Released(order, nowMs, shop.timeZone, enabled, onNotReleased = { viewModel.show(QueueSheet.PutBack(order.which)) })
            Pills { SaleSteps(order, mayAskVoid, enabled, viewModel) }
        } else {
            OtherSteps(order, mayAskVoid, enabled, nowMs, viewModel)
        }
    }
    if (!released) NextSteps(order, enabled, viewModel)
}

/** All that was sold with it, each with its photos and without amounts: what is owed is said above. */
@Composable
private fun BoughtItems(order: ShownOrder, pictures: PriceListPictures, photos: OrderPhotos) = Column {
    val problem = photos.state.collectAsStateWithLifecycle().value.problem
    Text(stringResource(R.string.order_bought), style = MaterialTheme.typography.titleSmall, modifier = Modifier.semantics { heading() })
    order.order.items.boughtTogether.forEach { (inPackage, things) ->
        inPackage?.let { BoughtRow(it.name, it.quantity, pictures.of(it.itemId.orEmpty(), ItemKind.Package)) }
        things.forEach {
            BoughtRow(it.name, it.quantity, pictures.of(it.itemId.orEmpty(), it.kind), small = inPackage != null)
            PhotosOf(it, order, photos, problem, Modifier.padding(start = if (inPackage != null) 24.dp else 0.dp))
        }
    }
}

/** A row for each single one of [item] that has photos, or can get them. */
@Composable
private fun PhotosOf(item: SoldItem, order: ShownOrder, photos: OrderPhotos, problem: OrderPhotoProblem?, modifier: Modifier) {
    val isOpen = order.canChangePhotos(item)
    val ones = order.order.onesOf(item).filter { it.saysAnything || it.place != null && (isOpen || it.place == problem?.place) }
    if (ones.isEmpty() && !item.changeWaiting) return
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = modifier.padding(vertical = 4.dp)) {
        ones.forEach { one ->
            Column {
                val change = PhotoChange({ photos.take(order, one) }, { photos.take(order, one, replacing = it) }, { photos.remove(order, one, it) })
                SoldPhotos(one, photos.shown, change.takeIf { isOpen && one.place != null })
                problem?.takeIf { it.place == one.place }?.let { ProblemText(photoProblemText(it.why)) }
            }
        }
        if (item.changeWaiting) Text(stringResource(R.string.order_photo_waiting), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning)
    }
}

@Composable
private fun photoProblemText(why: OrderPhotoProblem.Why): String = when (why) {
    OrderPhotoProblem.Why.Closed -> stringResource(R.string.order_photo_started)
    OrderPhotoProblem.Why.ChangedElsewhere -> stringResource(R.string.order_photo_changed)
    OrderPhotoProblem.Why.AreAll -> stringResource(R.string.order_photo_most)
    OrderPhotoProblem.Why.Needed -> stringResource(R.string.order_photo_needed)
    OrderPhotoProblem.Why.TabletFull -> stringResource(R.string.problem_tablet_full)
    is OrderPhotoProblem.Why.Refused -> why.message ?: stringResource(R.string.queue_not_recorded)
}

/** [small] for an item of the package above it, whose name it is right under. */
@Composable
private fun BoughtRow(name: String, quantity: Long?, picture: ItemPicture, small: Boolean = false) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}
        .padding(start = if (small) 24.dp else 0.dp).padding(vertical = if (small) 3.dp else 4.dp),
) {
    if (!largeFont()) Picture(picture, Modifier.size(if (small) 28.dp else 52.dp))
    Text(
        name,
        style = if (small) MaterialTheme.typography.bodySmall else MaterialTheme.typography.titleSmall,
        modifier = Modifier.weight(1f, fill = false),
    )
    quantity?.let { Text(stringResource(R.string.times, it), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
}

/** The number as on the bag, and the name with its button. */
@Composable
private fun Head(order: ShownOrder, enabled: Boolean, onRename: () -> Unit) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.fillMaxWidth(),
) {
    val spoken = listOfNotNull(stringResource(R.string.order_spoken, order.order.number), order.order.name).joinToString(", ")
    Column(
        modifier = Modifier.weight(1f).semantics(mergeDescendants = true) {
            heading()
            contentDescription = spoken
        },
    ) {
        Text(order.order.number.toString(), style = MaterialTheme.typography.displaySmall)
        order.order.name?.let { Text(it, style = MaterialTheme.typography.titleLarge) }
    }
    OutlinedPill(stringResource(if (order.order.name == null) R.string.order_add_name else R.string.order_change_name), onRename, enabled = enabled)
}

private val ShownOrder.canPack get() = now.laundry.let { it != null && it.stage != Stage.Ready }
private val ShownOrder.packIsNext get() = now.laundry?.stage.let { it == Stage.Drying || it == Stage.ToFold }

/** What is next, always in sight below the rest of the order, with until when its photos can change. */
@Composable
private fun NextSteps(order: ShownOrder, enabled: Boolean, viewModel: QueueViewModel) = Column(
    verticalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp),
) {
    val open = order.order.items.filter(order::canChangePhotos).mapNotNull { it.orderPart }.toSet()
    if (OrderPart.Services in open) PhotosUntil(R.string.order_photos_until_start)
    if (OrderPart.Laundry in open) PhotosUntil(R.string.order_photos_until_load)
    ServiceStep(order, enabled, viewModel)
    if (order.packIsNext) WideButton(stringResource(R.string.order_packed), viewModel::pack, enabled = enabled)
    if (order.now.stage == Stage.Ready) {
        WideButton(stringResource(if (order.now.laundry == null) R.string.order_release else R.string.order_released), viewModel::release, enabled = enabled)
    }
    val bag = order.now.bags.singleOrNull()
    if (bag != null && order.canPack && !order.packIsNext) BagNext(order, bag, main = true, enabled, viewModel)
}

@Composable
private fun PhotosUntil(@StringRes words: Int) =
    Text(stringResource(words), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)

@Composable
private fun OtherSteps(order: ShownOrder, mayAskVoid: Boolean, enabled: Boolean, nowMs: Long, viewModel: QueueViewModel) {
    val bags = order.now.bags
    val canPack = order.canPack
    val packIsNext = order.packIsNext
    if (canPack && bags.size == 1) {
        if (packIsNext) BagNext(order, bags.single(), main = false, enabled, viewModel)
        BagOthers(order, bags.single(), enabled, viewModel)
    }
    if (canPack && bags.size > 1) {
        bags.forEach { bag ->
            HorizontalDivider(color = AppColors.Divider)
            Column {
                val names = bag.runs.map { order.order.nameOf(it.run) }.joinToString()
                Text(stringResource(R.string.order_load, bag.no, names), style = MaterialTheme.typography.titleSmall)
                Text(whereabouts(order, bag, nowMs), style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText)
            }
            BagNext(order, bag, main = false, enabled, viewModel)
            BagOthers(order, bag, enabled, viewModel)
        }
        HorizontalDivider(color = AppColors.Divider)
    }
    Pills {
        if (canPack && !packIsNext) OutlinedPill(stringResource(R.string.order_packed), viewModel::pack, enabled = enabled)
        if (order.now.stage != Stage.Ready) OutlinedPill(stringResource(R.string.order_release_now), viewModel::release, enabled = enabled)
        UndoSteps(order, enabled, viewModel)
        SaleSteps(order, mayAskVoid, enabled, viewModel)
    }
}

/** What is next about its services; releasing them is a step of the whole order. */
@Composable
private fun ServiceStep(order: ShownOrder, enabled: Boolean, viewModel: QueueViewModel) {
    val next = order.nextService?.takeIf { it == ServiceAction.Start || it == ServiceAction.Done } ?: return
    val label = stringResource(next.label)
    val onClick = { viewModel.serve(order) }
    if (order.now.laundry == null) {
        WideButton(label, onClick, enabled = enabled)
        return
    }
    val names = serviceNames(order).joinToString()
    val spoken = stringResource(R.string.order_for, label, names)
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth()) {
        Text(names, style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
        PillButton(label, onClick, Modifier.semantics { contentDescription = spoken }, enabled)
    }
}

/** Each part has a last step of its own; which one is said only when both have. */
@Composable
private fun UndoSteps(order: ShownOrder, enabled: Boolean, viewModel: QueueViewModel) {
    val parts = order.parts.filter { order.now.of(it)?.undoesNext != null }
    parts.forEach { part ->
        val label = when {
            parts.size == 1 -> R.string.order_undo_last
            part == QueuePart.Laundry -> R.string.order_undo_laundry
            else -> R.string.order_undo_service
        }
        OutlinedPill(stringResource(label), { viewModel.undoLast(part) }, enabled = enabled)
    }
}

@Composable
private fun Pills(content: @Composable FlowRowScope.() -> Unit) =
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp), content = content)

/** What can be done about the order's sale, at any stage. */
@Composable
private fun SaleSteps(order: ShownOrder, mayAskVoid: Boolean, enabled: Boolean, viewModel: QueueViewModel) {
    if (order.order.owedMinor != null) OutlinedPill(stringResource(R.string.payment_take), viewModel::takePayment, enabled = enabled)
    if (mayAskVoid) OutlinedPill(stringResource(R.string.void_request), { viewModel.show(QueueSheet.Void(order.which)) }, enabled = enabled)
}

private fun ShownOrder.worksAgain(bag: Bag) = bag.inside?.let(::loadOf)?.again == true

/** Several bags have the same buttons, so each says what it is for. */
@Composable
private fun ShownOrder.about(label: String, bag: Bag, run: RunNow): Modifier {
    val name = order.nameOf(run.run)
    val spoken = if (now.bags.size == 1) stringResource(R.string.order_for, label, name) else stringResource(R.string.order_for_load, label, name, bag.no)
    return Modifier.semantics { contentDescription = spoken }
}

/** The next step of one bag; [main] when it is the only one and this is the order's. */
@Composable
private fun BagNext(order: ShownOrder, bag: Bag, main: Boolean, enabled: Boolean, viewModel: QueueViewModel) {
    val next = @Composable { label: String, run: RunNow, onClick: () -> Unit ->
        val about = order.about(label, bag, run)
        if (main) WideButton(label, onClick, about, enabled) else OutlinedPill(label, onClick, about, enabled)
    }
    val waiting = bag.waiting
    val inside = bag.inside
    if (waiting != null) {
        next(stringResource(if (waiting.isWash) R.string.order_put_in_washer else R.string.order_put_in_dryer), waiting) {
            viewModel.show(QueueSheet.PickMachine(order.which, waiting.run, wrong = false))
        }
    } else if (inside != null && !order.worksAgain(bag)) {
        next(stringResource(R.string.order_taken_out), inside) { viewModel.mark(QueueStep.TakeOut, inside.run) }
    }
}

@Composable
private fun BagOthers(order: ShownOrder, bag: Bag, enabled: Boolean, viewModel: QueueViewModel) = Pills {
    val other = @Composable { label: String, run: RunNow, onClick: () -> Unit -> OutlinedPill(label, onClick, order.about(label, bag, run), enabled) }
    val waiting = bag.waiting
    val inside = bag.inside
    if (inside != null && waiting != null && !order.worksAgain(bag)) {
        other(stringResource(R.string.order_taken_out), inside) { viewModel.mark(QueueStep.TakeOut, inside.run) }
    }
    inside?.let { run ->
        other(stringResource(if (run.isWash) R.string.order_wrong_washer else R.string.order_wrong_dryer), run) {
            viewModel.show(QueueSheet.PickMachine(order.which, run.run, wrong = true))
        }
    }
    if (waiting != null && inside == null) {
        other(stringResource(R.string.order_not_done), waiting) { viewModel.show(QueueSheet.NotDone(order.which, waiting.run)) }
    }
}

/** Its machine works again and nobody marked the clothes as taken out, so they may be out (014 AS2-12). */
@Composable
private fun StartedAgain(run: RunNow, enabled: Boolean, viewModel: QueueViewModel) = Column {
    val machine = run.machine?.name.orEmpty()
    Text(stringResource(R.string.queue_again, machine), style = MaterialTheme.typography.titleSmall)
    Pills {
        OutlinedPill(stringResource(R.string.order_taken_out), { viewModel.mark(QueueStep.TakeOut, run.run) }, enabled = enabled)
        OutlinedPill(stringResource(R.string.order_still_in), { viewModel.mark(QueueStep.StillIn, run.run) }, enabled = enabled)
    }
}

@Composable
private fun whereabouts(order: ShownOrder, bag: Bag, nowMs: Long): String {
    val inside = bag.inside ?: bag.dry?.takeIf { bag.waiting == null && it.state == RunState.In }
    return when {
        inside != null -> placeOf(inside, order, nowMs).shown
        bag.waiting != null -> stringResource(R.string.load_waiting)
        bag.runs.any { it.state == RunState.Out } -> stringResource(R.string.load_done)
        else -> stringResource(R.string.load_not_done)
    }
}

@Composable
private fun NameSheet(order: ShownOrder, busy: Boolean, problem: String?, onSave: (String) -> Unit, onBack: () -> Unit) = AppSheet(onBack) {
    var name by rememberSaveable { mutableStateOf(order.order.name.orEmpty()) }
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(horizontal = ScreenMargin)) {
        FormField(
            value = name,
            onValueChange = { name = it.take(LONGEST_NAME) },
            label = stringResource(R.string.order_name_of, order.order.number),
            enabled = !busy,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done),
        )
        problem?.let { ProblemText(it) }
        WideButton(stringResource(R.string.order_save), { onSave(name) }, enabled = name.isNotBlank(), busy = busy)
        OutlinedPill(stringResource(R.string.order_back), onBack, Modifier.fillMaxWidth(), enabled = !busy)
    }
}

@Composable
fun queueProblemText(problem: QueueProblem, nowMs: Long, shop: Shop): String = when (problem) {
    QueueProblem.OrderChanged -> stringResource(R.string.queue_order_changed)
    QueueProblem.AlreadyPaid -> stringResource(R.string.payment_already)
    QueueProblem.PhotoLost -> stringResource(R.string.photo_not_saved)
    is QueueProblem.AndPhotoLost -> "${queueProblemText(problem.problem, nowMs, shop)} ${stringResource(R.string.photo_not_saved)}"
    is QueueProblem.ReferenceUsed -> usedReferenceText(problem.used, shop)
    QueueProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
    is QueueProblem.AlreadyReleased -> releasedText(problem.ms, problem.by, nowMs, shop.timeZone)
    is QueueProblem.Refused -> problem.message ?: stringResource(R.string.queue_not_recorded)
}

private val RunNow.isWash get() = run.kind == MachineKind.Washer
