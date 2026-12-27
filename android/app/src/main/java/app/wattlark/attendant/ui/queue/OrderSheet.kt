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
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.queue.Bag
import app.wattlark.attendant.queue.Extended
import app.wattlark.attendant.queue.RunNow
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.bags
import app.wattlark.attendant.queue.boughtTogether
import app.wattlark.attendant.queue.laterMinor
import app.wattlark.attendant.queue.nameApart
import app.wattlark.attendant.queue.nameOf
import app.wattlark.attendant.queue.parcels
import app.wattlark.attendant.queue.withOpenPhotos
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.sale.LONGEST_NAME
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.sale.usedReferenceText
import app.wattlark.attendant.ui.shift.VoidRequestSheet
import app.wattlark.attendant.ui.shift.voidsLaterText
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
        is QueueSheet.Steps -> OrderSheet(order, state.mayAskVoid(order), state.busy, problem, nowMs, shop, state.pictures, viewModel) { of ->
            val places = state.draftOf(order, of)?.places.orEmpty().map { it.number }
            return@OrderSheet { piece -> if (piece in places) ({ viewModel.adding.open(order, of, piece) }) else null }
        }
        is QueueSheet.WhichOne -> WhichOne(order, viewModel)
        is QueueSheet.PickMachine -> MachinePicker(sheet, order.label, state, states, problem, viewModel)
        is QueueSheet.NotDone -> WhyNotDone(order.order.nameApart(sheet.run), state.busy, problem, viewModel::notDone, back)
        is QueueSheet.Packing -> PackedSheet(sheet, order, state, states, problem, viewModel)
        is QueueSheet.Rename -> NameSheet(order, state.busy, problem, viewModel::rename, back)
        is QueueSheet.WhichItem -> WhichItem(sheet, order, state.busy, problem, state.pictures, viewModel.photos.shown, viewModel)
        is QueueSheet.ReleaseSome -> ReleaseSome(sheet, order, state.busy, problem, state.pictures, viewModel.photos.shown, viewModel, back)
        is QueueSheet.Release -> ReleaseSheet(order, sheet.from, state.busy, problem, viewModel::releaseEarly) { sheet.from?.let(viewModel::show) ?: back() }
        is QueueSheet.PutBack -> PutBackSheet(state.busy, problem, viewModel::putBack, back)
        is QueueSheet.Void -> VoidRequestSheet(orderVoidMessage(order, shop.currency), state.busy, problem, viewModel::requestVoid, back)
        is QueueSheet.AddOns -> AddOnsToOrder(sheet, shop.currency, state.ownUnits, problem, viewModel.adding, viewModel::payAddOns, back)
        // In place of the tabs, not over the queue.
        is QueueSheet.Paying, null -> Unit
    }
}

/** What was added later goes with the first sale, so it is named (024 AS8-9). */
@Composable
private fun orderVoidMessage(order: ShownOrder, currency: String): String =
    listOfNotNull(stringResource(R.string.order_void_message), voidsLaterText(order.order.laterMinor, currency)).joinToString(" ")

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
    addOnsOf: (Extended) -> OpenAddOns,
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
            if (released) Text(stringResource(Stage.Released.label), style = MaterialTheme.typography.titleSmall) else LaundryNow(order, nowMs)
            moneyLines(order, shop.currency).forEach { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
        }
        order.now.queues.forEach { QueueOfOrder(order, it, enabled, nowMs, shop.timeZone, pictures, viewModel.photos.shown, viewModel) }
        BoughtItems(order, pictures, viewModel.photos, addOnsOf)
        order.now.runs.filter { order.loadOf(it)?.again == true }
            .forEach { StartedAgain(it, enabled, viewModel) }
        Releases(order, nowMs, shop.timeZone, enabled, onNotReleased = { viewModel.show(QueueSheet.PutBack(order.which, it.key)) })
        if (released) {
            Pills { SaleSteps(order, mayAskVoid, enabled, viewModel) }
        } else {
            OtherSteps(order, mayAskVoid, enabled, nowMs, viewModel)
        }
    }
    if (!released) NextSteps(order, enabled, viewModel)
}

/** How far the laundry is; with a queue beside it says that it is the laundry. */
@Composable
private fun LaundryNow(order: ShownOrder, nowMs: Long) {
    val laundry = order.now.laundry ?: return
    val stage = stringResource(laundry.stage.label)
    Text(
        if (order.now.queues.isEmpty()) stage else stringResource(R.string.part_stage, stringResource(R.string.part_laundry), stage.lowercase()),
        style = MaterialTheme.typography.titleSmall,
    )
    if (laundry.stage == Stage.Released) return
    laundryLines(order, nowMs, withMachines = order.now.bags.size == 1).forEach {
        Text(it.shown, style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText)
    }
}

/** All that was sold with it, each with its photos and add-ons and without amounts: what is owed is said above. */
@Composable
private fun BoughtItems(order: ShownOrder, pictures: PriceListPictures, photos: OrderPhotos, addOnsOf: (Extended) -> OpenAddOns) = Column {
    val problem = photos.state.collectAsStateWithLifecycle().value.problem
    Text(stringResource(R.string.order_bought), style = MaterialTheme.typography.titleSmall, modifier = Modifier.semantics { heading() })
    order.order.items.boughtTogether.forEach { bought ->
        val inPackage = bought.inPackage
        inPackage?.let { BoughtRow(it.name, it.quantity, pictures.of(it.itemId.orEmpty(), ItemKind.Package)) }
        bought.items.forEach {
            BoughtRow(it.name, it.quantity, pictures.of(it.itemId.orEmpty(), it.kind), small = inPackage != null)
            SingleItems(it, order, photos, problem, pictures, if (inPackage == null) addOnsOf(Extended(it.kind, it.name)) else { _ -> null })
        }
        inPackage?.let { SinglePackages(it, pictures, photos.shown, addOnsOf(Extended(ItemKind.Package, it.name))) }
    }
}

/** [small] for an item of the package above it, whose name it is right under. */
@Composable
private fun BoughtRow(name: String, quantity: Long?, picture: ItemPicture, small: Boolean = false) = Row(
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(12.dp),
    modifier = (if (small) Modifier.underBought() else Modifier.fillMaxWidth()).semantics(mergeDescendants = true) {}
        .padding(vertical = if (small) 3.dp else 4.dp),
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

private val ShownOrder.canPack get() = now.laundry.let { it != null && it.stage < Stage.Ready }
private val ShownOrder.packIsNext get() = now.laundry?.stage.let { it == Stage.Drying || it == Stage.ToFold }

/** What is next, always in sight below the rest of the order, with until when its photos can change. */
@Composable
private fun NextSteps(order: ShownOrder, enabled: Boolean, viewModel: QueueViewModel) = Column(
    verticalArrangement = Arrangement.spacedBy(12.dp),
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp),
) {
    val (laundry, items) = order.withOpenPhotos.partition { it.kind.machine != null }
    if (items.isNotEmpty()) PhotosUntil(R.string.order_photos_until_start)
    if (laundry.isNotEmpty()) PhotosUntil(R.string.order_photos_until_load)
    if (order.packIsNext) WideButton(stringResource(R.string.order_packed), viewModel::pack, enabled = enabled)
    val bag = order.now.bags.singleOrNull()
    if (bag != null && order.canPack && !order.packIsNext) BagNext(order, bag, main = true, enabled, viewModel)
    ReleaseSteps(order, enabled, viewModel)
}

/** All that is left, at once when it is ready, or a part of it (028 AS4-1, AS4-2). */
@Composable
private fun ReleaseSteps(order: ShownOrder, enabled: Boolean, viewModel: QueueViewModel) {
    val label = stringResource(R.string.order_release)
    val some = @Composable { modifier: Modifier -> OutlinedPill(stringResource(R.string.release_some), viewModel::releaseSome, modifier, enabled) }
    val isSeveral = order.now.parcels.size > 1
    if (order.now.stage == Stage.Ready) {
        WideButton(label, viewModel::release, enabled = enabled)
        if (isSeveral) some(Modifier.fillMaxWidth())
    } else {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedPill(label, viewModel::release, Modifier.weight(1f), enabled)
            if (isSeveral) some(Modifier.weight(1f))
        }
    }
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
        Pills {
            if (packIsNext) BagNext(order, bags.single(), main = false, enabled, viewModel)
            BagOthers(order, bags.single(), enabled, viewModel)
        }
    }
    if (canPack && bags.size > 1) {
        bags.forEach { bag ->
            HorizontalDivider(color = AppColors.Divider)
            Column {
                val names = bag.runs.map { order.order.nameOf(it.run) }.joinToString()
                Text(stringResource(R.string.order_load, bag.no, names), style = MaterialTheme.typography.titleSmall)
                Text(whereabouts(order, bag, nowMs), style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText)
            }
            Pills {
                BagNext(order, bag, main = false, enabled, viewModel)
                BagOthers(order, bag, enabled, viewModel)
            }
        }
        HorizontalDivider(color = AppColors.Divider)
    }
    Pills {
        if (canPack && !packIsNext) OutlinedPill(stringResource(R.string.order_packed), viewModel::pack, enabled = enabled)
        if (order.laundryUndo != null) {
            val undo = if (order.now.queues.isEmpty()) R.string.order_undo_last else R.string.order_undo_laundry
            OutlinedPill(stringResource(undo), viewModel::undoLaundry, enabled = enabled)
        }
        SaleSteps(order, mayAskVoid, enabled, viewModel)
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
private fun BagOthers(order: ShownOrder, bag: Bag, enabled: Boolean, viewModel: QueueViewModel) {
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
        bag.isReleased -> stringResource(R.string.stage_released)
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
    QueueProblem.Voided -> stringResource(R.string.queue_order_voided)
    QueueProblem.PhotoLost -> stringResource(R.string.photo_not_saved)
    is QueueProblem.AndPhotoLost -> "${queueProblemText(problem.problem, nowMs, shop)} ${stringResource(R.string.photo_not_saved)}"
    is QueueProblem.ReferenceUsed -> usedReferenceText(problem.used, shop)
    QueueProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
    is QueueProblem.AlreadyReleased -> releasedText(problem.ms, problem.by, nowMs, shop.timeZone)
    is QueueProblem.Refused -> problem.message ?: stringResource(R.string.queue_not_recorded)
}

private val RunNow.isWash get() = run.kind == MachineKind.Washer
