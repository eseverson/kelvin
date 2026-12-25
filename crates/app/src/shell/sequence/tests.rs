use rune::{Chord, ChordKey, ChordMod, Key, KeyEvent, KeyPlatform, Mods, Tx};

use super::super::keymap::{Keymap, Preset};
use super::super::layout_tests::open_pic;
use super::super::{State, View, find_bar};

fn event(chord: Chord) -> KeyEvent {
    let mut mods = Mods::default();
    for held in chord.mods_on(KeyPlatform::current()) {
        let add = match held {
            ChordMod::Primary => super::super::test_keys::primary(),
            ChordMod::Ctrl => super::super::test_keys::control(),
            ChordMod::Alt => Mods { alt: true, ..Mods::default() },
            ChordMod::Shift => Mods { shift: true, ..Mods::default() },
            ChordMod::Super => Mods { logo: true, ..Mods::default() },
        };
        mods = Mods { cmd: mods.cmd || add.cmd, ctrl: mods.ctrl || add.ctrl, logo: mods.logo || add.logo, alt: mods.alt || add.alt, shift: mods.shift || add.shift };
    }
    let key = match chord.key() {
        ChordKey::Char(c) if mods.cmd => Key::Command(c),
        ChordKey::Char(c) => Key::Text(c.to_string()),
        ChordKey::Enter => Key::Enter,
        ChordKey::Escape => Key::Escape,
        ChordKey::Backspace => Key::Backspace,
        ChordKey::Delete => Key::Delete,
        ChordKey::Home => Key::Home,
        ChordKey::End => Key::End,
        ChordKey::PageUp => Key::PageUp,
        ChordKey::PageDown => Key::PageDown,
        ChordKey::Function(n) => Key::Function(n),
        other => panic!("{other:?} is in no set"),
    };
    KeyEvent { key, mods }
}

#[test]
fn every_key_of_the_altium_and_eagle_sets_fires_the_command_it_names() {
    use super::super::keymap::Area;

    let areas = [Area::Board, Area::Schematic, Area::Symbol, Area::Manager, Area::Gerber, Area::DrawingSheet, Area::Viewer3d];
    let platform = KeyPlatform::current();
    let mut wrong = Vec::new();
    for preset in [Preset::Altium, Preset::Eagle] {
        let keymap = Keymap::with_hotkeys(preset, None);
        for id in keymap.set_ids() {
            for binding in keymap.binds.iter().filter(|binding| binding.id == id) {
                let Some(&area) = areas.iter().find(|area| binding.scope.applies(**area)) else { continue };
                for &chord in binding.keys.chords_on(platform) {
                    let first = keymap.actions(&event(chord), &Tx::default(), area).first().copied();
                    if first != Some(binding.action) {
                        wrong.push(format!("{preset:?} {id}: {chord} runs {first:?}"));
                    }
                }
            }
        }
        for area in areas {
            for binding in keymap.binds.iter().filter(|binding| binding.scope.applies(area)) {
                for &[first, second] in &binding.seq {
                    if !keymap.actions(&event(first), &Tx::default(), area).is_empty() {
                        wrong.push(format!("{preset:?} {area:?}: {first} is a shortcut and starts {}", binding.id));
                    }
                    if keymap.after(first, area).any(|(other, b)| other == second && b.action != binding.action) {
                        wrong.push(format!("{preset:?} {area:?}: {first}, {second} names two commands"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn press(rt: &mut rune::Runtime<State>, key: Key) {
    rt.key(KeyEvent { key, mods: Mods::default() });
    rt.frame(1.0 / 60.0);
}

fn text(key: &str) -> Key {
    Key::Text(key.to_owned())
}

#[test]
fn two_keys_run_their_command_and_escape_or_an_unknown_key_runs_nothing() {
    let mut rt = open_pic(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        s.keymap = Keymap::with_hotkeys(Preset::Altium, None);
        s.set_view(View::Board);
    });
    rt.frame(0.5);
    for end in [Key::Escape, text("j")] {
        press(&mut rt, text("p"));
        assert!(rt.state.keymap.pending.is_some(), "p waits for a second key");
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("sequence-list")), "the second keys are listed");
        press(&mut rt, end.clone());
        assert!(rt.state.keymap.pending.is_none() && rt.state.tools.active.is_none(), "{end:?} ends the wait and starts nothing");
    }
    press(&mut rt, text("p"));
    press(&mut rt, text("t"));
    assert!(rt.state.keymap.pending.is_none() && rt.state.tools.active.is_some(), "p then t starts routing");
}

#[test]
fn a_letter_typed_in_a_text_field_never_starts_a_two_key_shortcut() {
    let mut rt = open_pic(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        s.keymap = Keymap::with_hotkeys(Preset::Altium, None);
        s.set_view(View::Board);
        find_bar::open(s);
    });
    rt.frame(0.5);
    rt.frame(0.5);
    press(&mut rt, text("p"));
    assert!(rt.state.keymap.pending.is_none(), "the field took the letter");
}
