import {$, app, el, button, icon, rpc, page, status, task} from './base.js';
import {trace, resetTrace, showTrace} from './trace.js';

let collapsed = new Set(), cached = [], limit = 250;
const nameOf = n => n.component?.split('::').pop() || n.kind;
const marks = {screen:'S', component:'C', row:'↔', col:'↕', text:'T', button:'B', stack:'Z', image:'I'};
function kind(n) {
    const k = el('span', 'kind' + (n.component ? ' component' : ''), marks[n.kind] || '·');
    k.setAttribute('aria-hidden', 'true');
    return k;
}
function parents(n) {
    const path = [];
    const seen = new Set();
    while (n && !seen.has(n.id)) {
        path.push(n);
        seen.add(n.id);
        n = app.nodes.get(n.parent);
    }
    return path.reverse();
}
function pathFor(node) {
    const crumb = $('crumb');
    crumb.replaceChildren();
    for (const p of parents(node)) {
        if (crumb.childElementCount) crumb.append(icon('arrow'));
        crumb.append(p === node ? el('b', '', nameOf(p)) : button(nameOf(p), () => choose(p.id)));
    }
    crumb.scrollLeft = crumb.scrollWidth;
}
function source(point) {
    if (!point) return null;
    const location = point.file + ':' + point.line + ':' + point.column;
    const b = button(location, async () => {
        try {
            await navigator.clipboard.writeText(location);
            status('Copied ' + location);
        } catch { status(location); }
    }, 'flat');
    b.title = 'Copy source location';
    b.append(icon('copy'));
    return b;
}
function pair(label, value) {
    const row = el('div', 'pair');
    row.append(el('span', '', label), value instanceof Node ? value : el('code', '', value));
    return row;
}
function showInfo(n, owner, dependencies) {
    const details = $('details');
    const heading = el('div', 'row heading');
    const title = el('div', 'row');
    title.append(kind(n), el('h1', '', nameOf(n)));
    heading.append(title, el('span', 'muted', n.kind + ' #' + n.id));
    details.replaceChildren(heading);
    const info = el('div', 'box');
    if (n.native) info.append(pair('Native class', n.native));
    if (n.control_parent && n.control_parent !== n.parent) {
        const container = app.nodes.get(n.control_parent);
        if (container) info.append(pair('Container', button(nameOf(container) + ' #' + container.id, () => choose(container.id))));
    }
    if (n.component) info.append(pair('Component', n.component));
    if (n.source) info.append(pair('Declared', source(n.source)));
    if (n.callsite) info.append(pair('Created at', source(n.callsite)));
    if (owner && owner.id !== n.id) {
        const label = (owner.component || owner.kind).replaceAll('::','::\u200b') + ' #' + owner.id;
        info.append(pair('Owner', button(label, () => choose(owner.id))));
    }
    if (!info.childElementCount) info.append(pair('Scope', '#' + n.scope));
    details.append(el('h2', '', 'Instance'), info);
    const links = el('div', 'box');
    app.bindings.clear();
    app.reads.clear();
    for (const b of dependencies.bindings) {
        app.bindings.add(b.id);
        const prop = el('div', 'property');
        const row = el('div', 'row');
        row.append(el('code', '', b.property), el('span', 'muted', 'binding #' + b.id),
            el('span', 'muted', b.dependencies + (b.dependencies === 1 ? ' dependency' : ' dependencies')));
        prop.append(row);
        if (b.source) prop.append(source(b.source));
        if (b.output) {
            app.reads.add(b.output);
            prop.append(el('div', 'muted', 'Produces state ' + b.output));
        }
        for (const dep of b.reads) {
            app.reads.add(dep.state);
            const row = el('div', 'source');
            row.append(el('code', 'state', 'state ' + dep.state));
            if (dep.source) row.append(source(dep.source));
            prop.append(row);
        }
        if (b.dependencies > b.reads.length)
            prop.append(el('div', 'muted', (b.dependencies - b.reads.length) + ' more reads'));
        links.append(prop);
    }
    details.append(el('h2', '', 'State dependencies'));
    if (links.childElementCount) {
        details.append(links);
        if (dependencies.properties > dependencies.bindings.length)
            details.append(el('p', 'help', 'Showing ' + dependencies.bindings.length + ' of ' + dependencies.properties + ' bindings.'));
    } else {
        details.append(el('p', 'empty', n.component
            ? 'Select a child control to see its reactive properties.'
            : 'This instance has no direct subscriptions.'));
    }
    details.append(el('p', 'help', 'Select Record and interact with the app to follow updates. Source links copy the file, line and column.'));
    details.scrollTop = 0;
    pathFor(n);
    $('relatedName').textContent = 'Related to ' + nameOf(n) + ' #' + n.id;
}

function display() {
    const filter = $('search').value.trim().toLocaleLowerCase();
    const visible = new Set();
    if (filter) {
        for (const n of cached)
            if (n.search.includes(filter))
                for (const parent of parents(n)) visible.add(parent.id);
    }
    const box = $('nodes');
    const scroll = box.scrollTop;
    const fragment = document.createDocumentFragment();
    const groups = new Map();
    const shown = new Set();
    const children = new Set(cached.map(n => n.parent));
    let count = 0;
    for (const n of cached) {
        if (filter ? !visible.has(n.id) : n.parent != null && !shown.has(n.parent)) continue;
        if (++count > limit) {
            const more = button('Show more views', () => { limit += 250; display(); });
            fragment.append(more);
            break;
        }
        const line = el('div', 'branch' + (app.selected === n.id ? ' selected' : ''));
        const open = filter || !collapsed.has(n.id);
        // Only expanded parents are inserted in the map of visible groups.
        if (open) shown.add(n.id);
        if (children.has(n.id)) {
            const toggle = button('', () => {
                if (collapsed.has(n.id)) collapsed.delete(n.id);
                else collapsed.add(n.id);
                display();
                $(toggle.id)?.focus({preventScroll:true});
            }, 'disclose');
            toggle.append(icon('arrow'));
            toggle.setAttribute('aria-expanded', String(Boolean(open)));
            toggle.setAttribute('aria-label', (open ? 'Collapse ' : 'Expand ') + nameOf(n));
            toggle.id = 'fold-' + n.id;
            toggle.disabled = !!filter;
            line.append(toggle);
        } else line.append(el('span','spacer'));
        const b = button('', () => choose(n.id), 'entry');
        b.append(kind(n), el('span','label',nameOf(n)), el('span','muted','#' + n.id));
        b.id = 'view-' + n.id;
        b.title = (n.component || n.native || n.kind) + ' #' + n.id;
        b.setAttribute('aria-pressed', String(app.selected === n.id));
        line.append(b);
        const group = groups.get(n.parent) || fragment;
        group.append(line);
        if (children.has(n.id) && open) {
            const child = el('div', 'child');
            group.append(child);
            groups.set(n.id, child);
        }
    }
    if (!count) fragment.append(el('p','empty', filter ? 'No matching views' : 'No mounted views'));
    box.replaceChildren(fragment);
    box.scrollTop = scroll;
}

async function select(id) {
    const args = {window:app.window, view:id};
    const {node, owner} = await rpc('view.inspect',args);
    const dependencies = await rpc('state.dependencies',args);
    app.selected = id;
    showInfo(node,owner,dependencies);
    for (const parent of parents(app.nodes.get(id))) if (parent.id !== id) collapsed.delete(parent.id);
    display();
}
function choose(id, reveal = false) {
    if (!app.nodes.has(id)) return;
    task(async () => {
        if (reveal) {
            limit = Math.max(limit, cached.findIndex(n => n.id === id) + 1);
            $('search').value = '';
            page(false);
        }
        await select(id);
        const row = $('view-' + id);
        row?.focus({preventScroll:true});
        if (reveal && row) {
            const box = $('nodes');
            const top = row.getBoundingClientRect().top - box.getBoundingClientRect().top;
            if (top < 0 || top + row.offsetHeight > box.clientHeight)
                box.scrollTop += top - (box.clientHeight - row.offsetHeight) / 2;
        }
    });
}
// Page containers may receive their ID just before the owning screen.
// Assemble a connected tree regardless of how the host paginated the IDs.
function preorder(nodes) {
    const entries = new Map();
    for (const n of nodes) {
        if (!entries.has(n.parent)) entries.set(n.parent, []);
        entries.get(n.parent).push(n);
    }
    const stack = nodes.filter(n => n.parent == null || !app.nodes.has(n.parent)).reverse();
    const ordered = [];
    const seen = new Set();
    while (stack.length) {
        const n = stack.pop();
        if (seen.has(n.id)) continue;
        seen.add(n.id);
        ordered.push(n);
        const kids = entries.get(n.id) || [];
        for (let i=kids.length-1; i>=0; i--) stack.push(kids[i]);
    }
    return ordered;
}
async function tree(id, keep = false) {
    const list = [];
    let revision, after;
    if (id != null) {
        do {
            const reply = await rpc('tree.snapshot',{window:id, revision, after});
            revision = reply.revision;
            list.push(...reply.nodes);
            after = reply.next;
        } while (after);
    }
    if (!keep) {
        collapsed = new Set();
        $('search').value = '';
        limit = 250;
    }
    app.window = id;
    app.nodes = new Map(list.map(n => [n.id, n]));
    cached = preorder(list).map(n => ({...n, search:[n.component,n.kind,n.native,n.source?.file,'#' + n.id].join(' ').toLocaleLowerCase()}));
    $('revision').textContent = revision ? 'rev ' + revision : '';
    $('nodeCount').textContent = list.length + ' instances · ' + list.filter(n => n.native).length + ' native';
    const selected = keep && app.nodes.has(app.selected)
        ? app.selected : (list.find(n => n.kind === 'text') || list[0])?.id;
    if (selected) await select(selected);
    else {
        app.selected = null;
        app.reads.clear();
        app.bindings.clear();
        $('details').replaceChildren(el('p','empty','No active views. Open a window in the app and refresh.'));
        $('crumb').replaceChildren();
        display();
    }
}
async function refresh() {
    const session = await rpc('session.open');
    const newRun = app.run !== session.run;
    app.run = session.run;
    if (newRun) resetTrace();
    $('platform').textContent = ({ios:'iOS', macos:'macOS', windows:'Windows', android:'Android', web:'Web'})[session.platform] || session.platform;
    $('version').textContent = 'v' + session.version + ' · ' + session.run.slice(0, 8);
    const picker = $('window'), windows = [];
    let after;
    do {
        const reply = await rpc('window.list', {after});
        windows.push(...reply.windows);
        after = reply.next;
    } while (after);
    picker.replaceChildren(...windows.map(w => new Option(
        (w.embedded ? 'Embedded ' : 'Window ') + '#' + w.window + ' · ' + w.controls + ' controls', w.window)));
    const current = !newRun && windows.find(w => w.window === app.window);
    const root = current || windows.find(w => !w.embedded) || windows[0];
    if (root) picker.value = String(root.window);
    await tree(root?.window, Boolean(current));
    await showTrace();
}
$('refresh').onclick = () => task(refresh);
$('window').onchange = () => task(() => tree(Number($('window').value)));
$('search').oninput = () => {limit=250; display();};
$('inspect').onclick = () => page(false);
$('timeline').onclick = () => {
    page(true);
    task(showTrace);
};
document.addEventListener('keydown', e => {
    if (e.key === '/' && !e.metaKey && !e.ctrlKey && !e.altKey && !e.target.matches('input, select')) {
        e.preventDefault();
        page(false);
        $('search').focus();
    }
});
trace(choose);
task(refresh);
