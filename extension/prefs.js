import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

export default class MyClipsPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        const page = new Adw.PreferencesPage({title: 'MyClips', icon_name: 'edit-paste-symbolic'});
        const group = new Adw.PreferencesGroup({title: 'Raccourci clavier', description: 'Exemple : <Super><Shift>v. Un conflit est signalé dans la session GNOME.'});
        const row = new Adw.EntryRow({title: 'Raccourci', text: settings.get_strv('open-history')[0] ?? ''});
        const apply = new Gtk.Button({label: 'Appliquer', valign: Gtk.Align.CENTER});
        apply.connect('clicked', () => {
            const [valid, key, mods] = Gtk.accelerator_parse(row.text);
            if (valid && Gtk.accelerator_valid(key, mods)) {
                settings.set_strv('open-history', [Gtk.accelerator_name(key, mods)]);
                row.remove_css_class('error');
            } else {
                row.add_css_class('error');
            }
        });
        row.add_suffix(apply);
        group.add(row);
        page.add(group);
        window.add(page);
    }
}
