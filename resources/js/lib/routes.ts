// The owner screens' routes, one entry per handler in src/routes/web.rs.
// tests/f005_routes.rs checks this file against `route:list`, so keep one `name: route(...)` per line.

type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';
type Param = string | number;

export type Route<M extends Method = Method> = {
    method: M;
    path: string;
    url: (...params: Param[]) => string;
    form: (...params: Param[]) => { action: string; method: M };
};

function route<M extends Method>(method: M, path: string): Route<M> {
    const url = (...params: Param[]) => {
        let i = 0;

        return path.replace(/\{[a-z_]+\}/g, () => {
            if (i >= params.length) {
                throw new Error(`missing parameter for ${path}`);
            }

            return encodeURIComponent(String(params[i++]));
        });
    };

    return {
        method,
        path,
        url,
        form: (...params) => ({ action: url(...params), method }),
    };
}

/** `url` with the filters that are set. */
export function withFilters(
    url: string,
    filters: Record<string, string | null | undefined>,
): string {
    const set = Object.entries(filters).filter(
        (filter): filter is [string, string] => Boolean(filter[1]),
    );

    return set.length > 0 ? `${url}?${new URLSearchParams(set)}` : url;
}

export const setup = {
    show: route('get', '/setup'),
    store: route('post', '/setup'),
};

export const sessions = {
    create: route('get', '/login'),
    store: route('post', '/login'),
    destroy: route('post', '/logout'),
};

export const queues = {
    show: route('get', '/shops/{shop}/queue'),
};

export const orders = {
    show: route('get', '/orders/{order}'),
};

export const releasedOrders = {
    index: route('get', '/shops/{shop}/released'),
};

export const unpaidOrders = {
    index: route('get', '/shops/{shop}/unpaid'),
};

export const laterPayments = {
    store: route('post', '/orders/{order}/payments'),
};

export const paymentUndoRequests = {
    store: route('post', '/payments/{later_payment}/undo'),
};

export const paymentUndoDecisions = {
    store: route('post', '/undos/{payment_undo_request}/decision'),
};

export const orderSteps = {
    store: route('post', '/orders/{order}/steps'),
};

export const orderAdditions = {
    store: route('post', '/orders/{order}/additions'),
};

export const orderPhotos = {
    store: route('post', '/orders/{order}/photos'),
};

export const orderNames = {
    update: route('put', '/orders/{order}/name'),
};

export const receiptPhotos = {
    show: route('get', '/sales/{sale}/photo'),
};

export const paymentPhotos = {
    show: route('get', '/payments/{later_payment}/photo'),
};

export const home = {
    show: route('get', '/'),
};

export const shops = {
    create: route('get', '/shops/new'),
    store: route('post', '/shops'),
    edit: route('get', '/shops/{shop}/settings'),
    update: route('patch', '/shops/{shop}'),
};

export const shopStatuses = {
    show: route('get', '/shops/{shop}/status'),
};

export const shopLiveFeeds = {
    show: route('get', '/shops/{shop}/live'),
};

export const shopEvents = {
    index: route('get', '/shops/{shop}/events'),
};

export const machines = {
    index: route('get', '/shops/{shop}/machines'),
    store: route('post', '/shops/{shop}/machines'),
    update: route('patch', '/machines/{machine}'),
};

export const machineReadings = {
    index: route('get', '/shops/{shop}/machines/{machine}/readings'),
};

export const machineChannels = {
    update: route('put', '/machines/{machine}/channel'),
};

export const accountPasswords = {
    update: route('put', '/accounts/{account}/password'),
};

export const attendants = {
    index: route('get', '/shops/{shop}/attendants'),
    store: route('post', '/shops/{shop}/attendants'),
    update: route('patch', '/users/{user}'),
};

export const attendantPasswords = {
    update: route('put', '/users/{user}/password'),
};

export const phones = {
    index: route('get', '/shops/{shop}/devices'),
    destroy: route('delete', '/devices/{phone}'),
};

export const phoneEnrolments = {
    store: route('post', '/shops/{shop}/devices/enrolments'),
};

export const stock = {
    index: route('get', '/shops/{shop}/stock'),
    show: route('get', '/items/{catalogue_item}/stock'),
};

export const stockEntries = {
    store: route('post', '/shops/{shop}/stock'),
};

export const stockEntryReversals = {
    store: route('post', '/entries/{stock_entry}/reversal'),
};

export const catalogueItems = {
    index: route('get', '/shops/{shop}/prices'),
    store: route('post', '/shops/{shop}/prices'),
    update: route('patch', '/items/{catalogue_item}'),
    destroy: route('delete', '/items/{catalogue_item}'),
};

/** An item with all its variants (025). */
export const itemVariants = {
    update: route('put', '/items/{catalogue_item}/variants'),
};

/** The queues that the owner makes (028). */
export const shopQueues = {
    index: route('get', '/shops/{shop}/queues'),
    store: route('post', '/shops/{shop}/queues'),
    update: route('patch', '/queues/{queue}'),
    destroy: route('delete', '/queues/{queue}'),
};

export const queueOrders = {
    update: route('put', '/shops/{shop}/queues/order'),
};

/** The other networks that a scan searches (022). */
export const meterNetworks = {
    update: route('put', '/shops/{shop}/networks'),
};

/** In which order the kinds of items are sold (028). */
export const kindOrders = {
    update: route('put', '/shops/{shop}/kinds/order'),
};

export const paymentMethods = {
    index: route('get', '/shops/{shop}/payments'),
    store: route('post', '/shops/{shop}/payments'),
    update: route('patch', '/methods/{payment_method}'),
    destroy: route('delete', '/methods/{payment_method}'),
};

export const paymentCodeReadings = {
    store: route('post', '/shops/{shop}/codes'),
};

export const paymentMethodCodes = {
    show: route('get', '/methods/{payment_method}/code'),
    update: route('put', '/methods/{payment_method}/code'),
};

export const codeTrials = {
    show: route('get', '/methods/{payment_method}/trial'),
    store: route('post', '/methods/{payment_method}/trial'),
};

export const paymentsTaken = {
    index: route('get', '/shops/{shop}/payments/taken'),
};

export const receivedPayments = {
    update: route('put', '/payments/taken/{payment}/received'),
};

export const counters = {
    show: route('get', '/shops/{shop}/counter'),
};

export const shifts = {
    index: route('get', '/shops/{shop}/shifts'),
    show: route('get', '/shifts/{shift}'),
};

export const noShiftSales = {
    show: route('get', '/shops/{shop}/counter/{date}'),
};

export const itemSales = {
    index: route('get', '/shops/{shop}/items'),
};

export const sales = {
    store: route('post', '/shops/{shop}/sales'),
};

export const servicePhotos = {
    show: route('get', '/photos/{service_photo}'),
};

export const smallPhotos = {
    show: route('get', '/photos/{service_photo}/small'),
};

export const smallerPhotos = {
    store: route('post', '/shops/{shop}/photos'),
};

export const reconciliations = {
    index: route('get', '/shops/{shop}/reconciliations'),
};

export const machineReconciliations = {
    show: route('get', '/machines/{machine}/reconciliation'),
};

export const shiftReconciliations = {
    show: route('get', '/shifts/{shift}/reconciliation'),
};

export const shiftClosings = {
    store: route('post', '/shifts/{shift}/closing'),
};

export const voidRequests = {
    index: route('get', '/shops/{shop}/voids'),
    store: route('post', '/sales/{sale}/voids'),
};

export const voidDecisions = {
    store: route('post', '/voids/{void_request}/decision'),
};

export const heldRecords = {
    index: route('get', '/shops/{shop}/held'),
};

export const heldDecisions = {
    store: route('post', '/held/{phone_record}/decision'),
};

export const meters = {
    index: route('get', '/shops/{shop}/meters'),
    store: route('post', '/shops/{shop}/meters'),
};

export const meterPasswords = {
    update: route('put', '/meters/{meter}/password'),
};

export const meterChannels = {
    update: route('put', '/meters/{meter}/channels'),
};

export const meterEnablements = {
    store: route('post', '/meters/{meter}/enable'),
    destroy: route('post', '/meters/{meter}/disable'),
};

export const meterScans = {
    show: route('get', '/shops/{shop}/scan'),
    store: route('post', '/shops/{shop}/scan'),
};

export const system = {
    show: route('get', '/system'),
};

export const auditVerifications = {
    store: route('post', '/system/verify'),
};
