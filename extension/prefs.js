import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk';
import Gtk from 'gi://Gtk';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

const SHORTCUT_KEY = 'open-history';
const PRIMARY_MODIFIERS = Gdk.ModifierType.CONTROL_MASK | Gdk.ModifierType.ALT_MASK |
    Gdk.ModifierType.SUPER_MASK | Gdk.ModifierType.META_MASK;

function recordShortcut(window, settings) {
    const instructions = 'Appuyez sur une combinaison de touches.';
    const preview = new Gtk.ShortcutLabel({
        disabled_text: 'En attente du raccourci',
        halign: Gtk.Align.CENTER,
    });
    const dialog = new Adw.MessageDialog({
        transient_for: window,
        modal: true,
        heading: 'Modifier le raccourci',
        body: instructions,
        extra_child: preview,
    });
    dialog.add_response('cancel', 'Annuler');
    dialog.add_response('apply', 'Appliquer');
    dialog.set_close_response('cancel');
    dialog.set_response_appearance('apply', Adw.ResponseAppearance.SUGGESTED);
    dialog.set_response_enabled('apply', false);

    const keys = new Gtk.EventControllerKey({propagation_phase: Gtk.PropagationPhase.CAPTURE});
    keys.connect('key-pressed', (controller, keyval, _keycode, state) => {
        const modifiers = state & Gtk.accelerator_get_default_mod_mask();
        if (keyval === Gdk.KEY_Escape && modifiers === 0) {
            dialog.response('cancel');
            return true;
        }
        if (controller.get_current_event()?.is_modifier())
            return true;
        if (modifiers === 0 && (keyval === Gdk.KEY_Tab || keyval === Gdk.KEY_ISO_Left_Tab ||
            keyval === Gdk.KEY_Return || keyval === Gdk.KEY_KP_Enter || keyval === Gdk.KEY_space))
            return false;
        if (keyval === Gdk.KEY_ISO_Left_Tab && modifiers === Gdk.ModifierType.SHIFT_MASK)
            return false;

        const key = Gdk.keyval_to_lower(keyval);
        if (!(modifiers & PRIMARY_MODIFIERS) || !Gtk.accelerator_valid(key, modifiers)) {
            preview.accelerator = '';
            dialog.set_body('Utilisez Super, Ctrl ou Alt avec une autre touche.');
            dialog.set_response_enabled('apply', false);
            return true;
        }

        preview.accelerator = Gtk.accelerator_name(key, modifiers);
        dialog.set_body(instructions);
        dialog.set_response_enabled('apply', true);
        dialog.set_default_response('apply');
        return true;
    });
    dialog.add_controller(keys);
    dialog.connect('response', (_dialog, response) => {
        if (response === 'apply' && preview.accelerator)
            settings.set_strv(SHORTCUT_KEY, [preview.accelerator]);
        dialog.destroy();
    });
    dialog.present();
}

export default class MyClipsPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        const page = new Adw.PreferencesPage({title: 'MyClips', icon_name: 'edit-paste-symbolic'});
        const group = new Adw.PreferencesGroup({title: 'Raccourci clavier'});
        const row = new Adw.ActionRow({title: 'Ouvrir l’historique'});
        const shortcut = new Gtk.ShortcutLabel({disabled_text: 'Non défini'});
        const change = new Gtk.Button({label: 'Modifier le raccourci…', valign: Gtk.Align.CENTER});
        const reset = new Gtk.Button({
            label: 'Rétablir le raccourci par défaut',
            halign: Gtk.Align.END,
            css_classes: ['flat'],
        });
        const refresh = () => {
            const current = settings.get_strv(SHORTCUT_KEY);
            shortcut.accelerator = current[0] ?? '';
            const defaults = settings.get_default_value(SHORTCUT_KEY).deep_unpack();
            reset.sensitive = current.length !== defaults.length ||
                current.some((value, index) => value !== defaults[index]);
        };
        const changeSignal = settings.connect(`changed::${SHORTCUT_KEY}`, refresh);
        window.connect('close-request', () => {
            settings.disconnect(changeSignal);
            return false;
        });
        refresh();

        change.connect('clicked', () => recordShortcut(window, settings));
        reset.connect('clicked', () => settings.reset(SHORTCUT_KEY));
        row.add_suffix(shortcut);
        row.add_suffix(change);
        row.activatable_widget = change;
        group.add(row);
        group.add(reset);
        page.add(group);
        window.add(page);
    }
}
