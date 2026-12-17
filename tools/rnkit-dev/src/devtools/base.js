// Keep application data out of the DOM. Only protocol metadata is available.
// All strings, including type names from a custom renderer, go through textContent.
export const $ = id => document.getElementById(id);
export function el(tag, css, content) {
    const x = document.createElement(tag);
    if (css) x.className = css;
    if (content != null) x.textContent = content;
    return x;
}
export function icon(name) {
    const ns = 'http://www.w3.org/2000/svg';
    const x = document.createElementNS(ns, 'svg');
    const use = document.createElementNS(ns, 'use');
    x.setAttribute('aria-hidden', 'true');
    use.setAttribute('href', '#' + name);
    x.append(use);
    return x;
}
export function button(content, onClick, css) {
    const node = el('button', css, content);
    node.type = 'button';
    node.addEventListener('click', onClick);
    return node;
}
export function status(message) {
    $('result').textContent = message;
}
export const app = {
    run: null, window: null, nodes: new Map(), selected: null,
    bindings: new Set(), reads: new Set(), busy: false,
};
const message = {
    STALE_RUN: 'The app restarted. Refresh to inspect the new run.',
    STALE_VIEW: 'That view has been removed. Refresh the tree to see the current screen.',
    STALE_WINDOW: 'This window has closed. Refresh to list open windows.',
    STALE_SNAPSHOT: 'The tree changed while loading. Refresh when the screen settles.',
    HOST_UNAVAILABLE: 'No response from this host. Bring the app to the foreground and refresh.',
    NO_ACTIVE_BUILD: 'Waiting for an app build. Refresh when the app is ready.',
    HOST_BUSY: 'The host is busy. Refresh after the current build.',
    PROFILE_RUNNING: 'A recording is already in progress. Refresh to see it.',
    DISCONNECTED: 'Connection lost. Check rnkit dev and open a new DevTools link.',
    PRIVATE_LINK: 'Open the private DevTools link from your terminal.',
};
export async function task(fn, quiet = false) {
    if (app.busy) {
        // Never discard an explicit stop, selection, or refresh during a poll.
        if (!quiet) app.next = fn;
        return;
    }
    app.busy = true;
    $('refresh').disabled = true;
    if (!quiet) {
        $('notice').hidden = true;
        status('Reading host…');
    }
    try {
        await fn();
        if (!quiet) status('Connected · Values are excluded');
        $('platform').classList.add('ready');
    } catch (error) {
        $('notice').hidden = false;
        $('notice').textContent = message[error.message] || 'Could not load data. Refresh to try again.';
        $('platform').classList.remove('ready');
        status('Last snapshot · Refresh to reconnect');
    } finally {
        app.busy = false;
        $('refresh').disabled = false;
        if (app.next) {
            const next = app.next;
            app.next = null;
            task(next);
        }
    }
}

let key = location.hash.slice(1);
if (key) history.replaceState(null, '', location.pathname);
try {
    if (key) sessionStorage.setItem('panel', key);
    else key = sessionStorage.getItem('panel');
} catch { /* Private mode may disable session storage. */ }

let sequence = 0;
export async function rpc(method, args = {}) {
    if (!key) throw Error('PRIVATE_LINK');
    const id = ++sequence;
    const params = method === 'session.open' ? {} : {run: app.run, ...args};
    let response;
    try {
        response = await fetch('/rpc', {
            method: 'POST',
            credentials: 'omit',
            signal: AbortSignal.timeout(9000),
            headers: {'X-Rnkit-Panel':key, 'Content-Type':'application/json'},
            body: JSON.stringify({jsonrpc:'2.0', id, method, params}),
        });
    } catch { throw Error('DISCONNECTED'); }
    if (response.status === 403) throw Error('PRIVATE_LINK');
    if (!response.ok) throw Error('DISCONNECTED');
    const data = await response.json();
    if (data.error) throw Error(data.error.message);
    if (id !== data.id || !data.result) throw Error('INVALID_REPLY');
    return data.result;
}

export function page(history) {
    $('timeline').setAttribute('aria-pressed', String(history));
    $('inspect').setAttribute('aria-pressed', String(!history));
    const switching = $('history').hidden === history;
    $('history').hidden = !history;
    $('hierarchy').hidden = history;
    if (switching) window.scrollTo(0,0);
}
