import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';
import {capturePlan, isMarkedSecret, MAX_CAPTURE_BYTES, fitsCaptureBudget} from './capture-policy.js';

const TYPE = St.ClipboardType.CLIPBOARD;
const LIMIT = MAX_CAPTURE_BYTES;

export default class MyClips extends Extension {
    enable() {
        this._active = true;
        this._generation = (this._generation ?? 0) + 1;
        this._serial = 0;
        this._busy = false;
        this._paused = true;
        this._jobs = new Set();
        this._captureQueue = Promise.resolve();
        this._pendingBytes = 0;
        this._read = null;
        this._settings = this.getSettings();
        this._clipboard = St.Clipboard.get_default();
        this._selection = global.display.get_selection();
        this._clipboardWasSecret = isMarkedSecret(this._clipboard.get_mimetypes(TYPE) ?? []);
        this._button = new PanelMenu.Button(0.0, 'MyClips');
        this._icon = new St.Icon({icon_name: 'edit-paste-symbolic', style_class: 'system-status-icon'});
        this._button.add_child(this._icon);
        const open = new PopupMenu.PopupMenuItem('Ouvrir MyClips');
        open.connect('activate', () => this._open());
        this._button.menu.addMenuItem(open);
        this._status = new PopupMenu.PopupMenuItem('Connexion…', {reactive: false});
        this._button.menu.addMenuItem(this._status);
        this._pause = new PopupMenu.PopupMenuItem('Suspendre la capture');
        this._pause.connect('activate', () => {
            this._run(['toggle-pause']).then(() => this._poll()).catch(() => this._failure());
        });
        this._button.menu.addMenuItem(this._pause);
        const prefs = new PopupMenu.PopupMenuItem('Configurer le raccourci');
        prefs.connect('activate', () => this.openPreferences());
        this._button.menu.addMenuItem(prefs);
        Main.panel.addToStatusArea(this.uuid, this._button);
        this._bind();
        this._settingSignal = this._settings.connect('changed::open-history', () => this._bind());
        this._selectionSignal = this._selection.connect('owner-changed', (_selection, type, owner) => {
            if (type === Meta.SelectionType.SELECTION_CLIPBOARD)
                this._capture(owner);
        });
        this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1000, () => {
            this._poll();
            return GLib.SOURCE_CONTINUE;
        });
        this._poll();
    }

    _binary() {
        return this._settings.get_string('binary-path') || GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'myclips']);
    }

    _bind() {
        Main.wm.removeKeybinding('open-history');
        const action = Main.wm.addKeybinding('open-history', this._settings,
            Meta.KeyBindingFlags.NONE, Shell.ActionMode.NORMAL, () => this._open());
        if (action === Meta.KeyBindingAction.NONE)
            Main.notify('MyClips', 'Raccourci indisponible. Modifiez-le dans les préférences.');
    }

    _open() {
        try {
            const process = Gio.Subprocess.new([this._binary()], Gio.SubprocessFlags.NONE);
            process.wait_async(null, (p, result) => {
                try { p.wait_finish(result); } catch (_) { /* child already closed */ }
            });
        } catch (_) {
            this._failure();
        }
    }

    _run(args, bytes = null) {
        const generation = this._generation;
        return new Promise((resolve, reject) => {
            if (!this._active) { reject(new Error('Extension inactive')); return; }
            let process;
            try {
                let flags = Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_PIPE;
                if (bytes !== null)
                    flags |= Gio.SubprocessFlags.STDIN_PIPE;
                process = Gio.Subprocess.new([this._binary(), ...args], flags);
            } catch (error) { reject(error); return; }
            const job = {process, timer: 0};
            this._jobs.add(job);
            job.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 8000, () => {
                job.timer = 0;
                process.force_exit();
                return GLib.SOURCE_REMOVE;
            });
            process.communicate_async(bytes, null, (p, result) => {
                if (job.timer) GLib.source_remove(job.timer);
                this._jobs.delete(job);
                try {
                    const [, stdout] = p.communicate_finish(result);
                    if (!this._active || generation !== this._generation || !p.get_successful())
                        throw new Error('Commande indisponible');
                    resolve(JSON.parse(new TextDecoder().decode(stdout.get_data())));
                } catch (error) { reject(error); }
            });
        });
    }

    _capture(owner) {
        const serial = ++this._serial;
        const generation = this._generation;
        this._cancelRead();
        if (!this._active || !owner)
            return;
        const types = this._clipboard.get_mimetypes(TYPE) ?? [];
        // Mutter may keep the last clipboard data in memory without its original marker.
        this._clipboardWasSecret = isMarkedSecret(types) ||
            (this._clipboardWasSecret && owner instanceof Meta.SelectionSourceMemory);
        if (this._clipboardWasSecret || this._paused || Main.sessionMode.isLocked)
            return;
        const plan = capturePlan(types);
        if (!plan) return;
        const budget = LIMIT - this._pendingBytes;
        if (budget <= 0) {
            Main.notify('MyClips', 'Capture occupée : copie ignorée.');
            return;
        }
        const received = bytes => {
            if (!bytes || !this._active || generation !== this._generation || serial !== this._serial) return;
            const size = bytes.get_size();
            if (!fitsCaptureBudget(size, this._pendingBytes, budget)) {
                Main.notify('MyClips', 'Copie ignorée : limite de capture de 200 Mio atteinte.');
                return;
            }
            this._pendingBytes += size;
            this._captureQueue = this._captureQueue.then(() => {
                if (!this._active || generation !== this._generation) return;
                return this._run(['ingest', plan.mime], bytes).then(result => {
                    if (result === 'TooLarge')
                        Main.notify('MyClips', 'Copie ignorée : elle dépasse la limite de stockage.');
                });
            }).catch(() => this._failure()).finally(() => {
                if (generation === this._generation) this._pendingBytes -= size;
            });
        };
        const output = Gio.MemoryOutputStream.new_resizable();
        const cancellable = new Gio.Cancellable();
        const read = {cancellable, timer: 0};
        this._read = read;
        read.timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 5000, () => {
            read.timer = 0;
            cancellable.cancel();
            return GLib.SOURCE_REMOVE;
        });
        this._selection.transfer_async(Meta.SelectionType.SELECTION_CLIPBOARD,
            plan.source, budget + 1, output, cancellable, (selection, result) => {
                if (read.timer) { GLib.source_remove(read.timer); read.timer = 0; }
                if (this._read === read) this._read = null;
                try {
                    selection.transfer_finish(result);
                    output.close(null);
                    received(output.steal_as_bytes());
                } catch (_) {
                    try { output.close(null); } catch (_) { /* cancelled stream */ }
                }
            });
    }

    _cancelRead() {
        if (!this._read) return;
        this._read.cancellable.cancel();
        if (this._read.timer) { GLib.source_remove(this._read.timer); this._read.timer = 0; }
        this._read = null;
    }

    async _poll() {
        if (!this._active || this._busy) return;
        this._busy = true;
        const generation = this._generation;
        try {
            const state = await this._run(['bridge']);
            if (!this._active || generation !== this._generation) return;
            this._paused = state.paused;
            this._pause.label.text = state.paused ? 'Reprendre la capture' : 'Suspendre la capture';
            this._status.label.text = state.paused ? 'Capture en pause' : state.blocked ? 'Stockage bloqué par les favoris' : 'Capture active · stockage local';
            this._icon.icon_name = state.paused || state.blocked ? 'media-playback-pause-symbolic' : 'edit-paste-symbolic';
            if (state.restore && state.restore.expires_at > GLib.get_real_time() / 1_000_000 && !Main.sessionMode.isLocked) {
                const bytes = new GLib.Bytes(GLib.base64_decode(state.restore.data));
                this._clipboard.set_content(TYPE, state.restore.mime === 'text/plain' ? 'text/plain;charset=utf-8' : state.restore.mime, bytes);
                await this._run(['ack', String(state.restore.token)]);
            }
        } catch (_) {
            if (this._active && generation === this._generation) this._failure();
        } finally {
            if (generation === this._generation) this._busy = false;
        }
    }

    _failure() {
        if (this._active) {
            this._status.label.text = 'Connexion impossible · vérifier le binaire Rust';
            this._icon.icon_name = 'dialog-warning-symbolic';
        }
    }

    disable() {
        this._active = false;
        this._generation++;
        this._cancelRead();
        if (this._timer) GLib.source_remove(this._timer);
        this._timer = 0;
        this._selection.disconnect(this._selectionSignal);
        this._settings.disconnect(this._settingSignal);
        Main.wm.removeKeybinding('open-history');
        for (const job of this._jobs) {
            if (job.timer) { GLib.source_remove(job.timer); job.timer = 0; }
            job.process.force_exit();
        }
        this._button.destroy();
        this._button = null;
        this._settings = null;
        this._clipboard = null;
    }
}
