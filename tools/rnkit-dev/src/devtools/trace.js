import {$, app, el, button, rpc, page, task} from './base.js';

const size = 80;
let select, profile, events = [], offset = 0, timer, pending, lastSelection;
const records = [...document.querySelectorAll('.record')];
export function resetTrace() {
    clearTimeout(timer);
    events = [];
    profile = null;
    offset = 0;
    pending = false;
    $('action').value = '';
    $('related').checked = false;
}
function related(e) {
    if (e.window === app.window && (e.view === app.selected || app.bindings.has(e.binding))) return true;
    return e.state && app.reads.has(e.state);
}
function location(e) {
    if (!e.view) return '—';
    const node = e.window === app.window && app.nodes.get(e.view);
    const label = (node ? node.kind : 'window ' + e.window) + ' #' + e.view;
    return node ? button(label, () => select(e.view, true)) : label;
}
function table() {
    const box = $('events');
    const action = $('action').value;
    const grouped = $('related').checked && app.selected;
    const matching = grouped ? new Set(events.filter(related).map(e => e.action).filter(Boolean)) : null;
    const list = events.filter(e =>
        (!action || String(e.action) === action) &&
        (!grouped || matching.has(e.action) || related(e)));
    const total = list.length;
    $('paging').hidden = total <= size;
    if (offset >= total) offset = 0;
    if (!total) {
        const msg = events.length ? 'No events match these filters.'
            : profile.active ? 'Recording. Interact with the app to see updates here.'
            : 'Select Record, interact with the app, then stop to inspect changes.';
        box.replaceChildren(el('p','empty',msg));
        return;
    }
    const end = Math.min(offset + size, total);
    $('range').textContent = (offset + 1) + '–' + end + ' of ' + total;
    $('back').disabled = !offset;
    $('more').disabled = end >= total;
    const grid = el('table');
    const head = grid.createTHead().insertRow();
    for (const title of ['Time (ms)', 'Action', 'Stage', 'Target', 'Reference', 'Duration']) {
        const th = el('th', '', title);
        th.scope = 'col';
        head.append(th);
    }
    const body = grid.createTBody();
    for (const e of list.slice(offset,end)) {
        const row = body.insertRow();
        row.dataset.seq = e.seq;
        row.setAttribute('aria-label', 'Event ' + e.seq + ' at ' + (e.at_us / 1000).toFixed(3) + ' ms');
        const meta = [e.input, e.binding && 'binding #' + e.binding, e.state && 'state ' + e.state];
        const stage = el('span','tag ' + e.stage, e.stage);
        for (const item of [(e.at_us / 1000).toFixed(3), e.action ? '#' + e.action : '—',
            stage, location(e), meta.filter(Boolean).join(' · ') || '—',
            e.duration_us == null ? '—' : e.duration_us + ' μs']) row.insertCell().append(item);
    }
    box.replaceChildren(grid);
}

function render() {
    lastSelection = [app.window, app.selected].join('/');
    const active = profile.active;
    for (const b of records) {
        b.classList.toggle('active',active);
        b.textContent = active ? 'Stop' : 'Record';
        b.title = active ? 'Stop the current profile' : 'Start a new profile';
    }
    $('signal').hidden = !active;
    $('limit').disabled = active;
    $('eventFilter').hidden = !events.length;
    $('related').disabled = !app.selected;
    $('loss').hidden = !profile.dropped;
    if (profile.dropped) $('loss').textContent =
        profile.dropped + ' earlier events have left the buffer. Totals include them.';
    const stats = el('div','stats');
    const count = profile.counts;
    for (const [label, key] of [['Inputs','inputs'], ['Writes','writes'], ['Calculated','calculations'],
        ['Applied','applied'], ['Unchanged','unchanged'], ['Coalesced','coalesced']]) {
        const card = el('div','metric' + (key === 'applied' ? ' good' : ''));
        card.dataset.metric = key;
        card.append(el('strong','',count[key].toLocaleString()), el('span','',label));
        stats.append(card);
    }
    const desc = el('p','muted', (active ? 'Recording' : profile.capacity ? 'Stopped' : 'Ready') +
        ' · ' + events.length + ' events' + (profile.capacity ? ' · Buffer ' + profile.capacity +
            ' · Time limit ' + (profile.duration_ms / 1000) + ' s' : ''));
    const summary = el('p','help', count.builds + ' builds · ' + count.created + ' created · ' +
        count.removed + ' removed · ' + count.disposed + ' disposed · ' + count.commands + ' commands');
    $('report').replaceChildren(desc, stats, summary);
    const filter = $('action');
    const selected = filter.value;
    const seen = new Map();
    for (const e of events) {
        if (!seen.has(e.action)) seen.set(e.action, e.action ? '#' + e.action +
            (e.input ? ' · ' + e.input : '') : 'Outside an input');
    }
    filter.replaceChildren(new Option('All actions', ''));
    for (const [id, name] of seen) filter.add(new Option(name, id));
    if (selected && seen.has(Number(selected))) filter.value = selected;
    table();
}
function watch() {
    clearTimeout(timer);
    if (!profile?.active && !pending) return;
    timer = setTimeout(() => {
        if (app.busy || document.hidden) { watch(); return; }
        task(showTrace,true);
    }, pending ? 100 : 700);
}
export async function showTrace() {
    clearTimeout(timer);
    let changed = false;
    // Read at most eight pages in a single iteration, even while input is streaming.
    for (let pages=0; pages<8; pages++) {
        const after = events.at(-1)?.seq;
        const report = await rpc('trace.since', {after});
        const next = report.profile;
        if (profile?.since !== next.since || profile?.capacity !== next.capacity) {
            events = [];
            offset = 0;
            changed = true;
        }
        changed ||= profile?.active !== next.active || profile?.last !== next.last;
        profile = next;
        if (report.events.length) {
            events.push(...report.events);
            if (profile.capacity && events.length > profile.capacity)
                events.splice(0, events.length - profile.capacity);
            changed = true;
        }
        pending = report.next != null;
        if (!pending) break;
    }
    if (changed || lastSelection !== [app.window, app.selected].join('/')) render();
    watch();
}
export function trace(choose) {
    select = choose;
    for (const b of records) b.onclick = () => task(async () => {
        page(true);
        if (profile?.active) {
            const result = await rpc('profile.stop');
            profile = result.profile;
        } else {
            const result = await rpc('profile.start', {duration_ms:Number($('limit').value)});
            resetTrace();
            profile = result.profile;
        }
        render();
        await showTrace();
    });
    for (const item of ['action','related']) $(item).onchange = () => {offset=0;table();};
    $('back').onclick = () => {offset = Math.max(0,offset-size);table();};
    $('more').onclick = () => {offset += size;table();};
}
