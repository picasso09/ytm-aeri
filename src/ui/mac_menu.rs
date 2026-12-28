//! macOS: every menu after the app's own, in the bar's order. A menu item is its title and
//! what it runs, so adding one is a line here. `crate::macos` draws them.

use super::pages::SettingsTab;
use super::palette::{Act, Command, run_command};
use super::{App, LibTab, Page};

enum Run {
    /// As the command palette runs it.
    Palette(Command),
    Volume(bool),
    Native(Native),
}

/// What AppKit (or, for Close, the app's window) does by itself.
#[derive(Clone, Copy)]
pub enum Native {
    Minimize,
    Zoom,
    BringToFront,
    Close,
}

/// `None` is a separator.
type Entry = Option<Item>;

struct Item {
    title: &'static str,
    /// The shortcut's letter, with ⌘; none if empty.
    key: &'static str,
    /// ⌥ as well as ⌘.
    option: bool,
    run: Run,
}

struct Menu {
    heading: &'static str,
    /// The Window menu: macOS adds Fill, Center, Move & Resize and tiling to it.
    window: bool,
    entries: Vec<Entry>,
}

fn menu(heading: &'static str, entries: Vec<Entry>) -> Menu {
    Menu { heading, window: false, entries }
}

/// An entry that runs `run` when clicked.
fn entry(title: &'static str, run: Run) -> Entry {
    Some(Item {
        title,
        key: "",
        option: false,
        run
    })
}

/// An entry that runs `native` AppKit command when clicked, with ⌘`key`
fn native(title: &'static str, native: Native, key: &'static str) -> Entry {
    Some(Item {
        title,
        key,
        option: false,
        run: Run::Native(native)
    })
}

/// `entry` with ⌘ and `key`.
fn command_key(key: &'static str, entry: Entry) -> Entry {
    entry.map(|item| Item {
        key,
        option: false,
        ..item
    })
}

/// `entry` with ⌥⌘ and `key`.
fn option_key(key: &'static str, entry: Entry) -> Entry {
    entry.map(|item| Item {
         key,
         option: true,
         ..item })
}

fn page(title: &'static str, page: Page) -> Entry {
    entry(title, Run::Palette(Command::Go(page)))
}

fn setting(tab: SettingsTab) -> Entry {
    entry(tab.label(), Run::Palette(Command::Setting(tab, tab.label())))
}

fn menus() -> Vec<Menu> {
    use SettingsTab as S;
    vec![
        menu(tr!("window-mac-file"), vec![
            entry(tr!("ui-new-playlist"), Run::Palette(Command::Act(Act::NewPlaylist))),
            entry(tr!("recognize-song"), Run::Palette(Command::Act(Act::Recognize))),
            None,
            setting(S::General),
            setting(S::Downloads),
        ]),
        menu(tr!("window-mac-song"), vec![
            entry(tr!("ui-like-song"), Run::Palette(Command::Act(Act::Like))),
            entry(tr!("ui-dislike-song"), Run::Palette(Command::Act(Act::Dislike))),
            entry(tr!("ui-add-playlist"), Run::Palette(Command::Act(Act::AddToPlaylist))),
            entry(tr!("player-start-radio"), Run::Palette(Command::Act(Act::Radio))),
            None,
            entry(tr!("player-go-to-album"), Run::Palette(Command::Act(Act::Album))),
            entry(tr!("player-go-to-artist"), Run::Palette(Command::Act(Act::Artist))),
            None,
            entry(tr!("ui-copy-link"), Run::Palette(Command::Act(Act::CopyLink))),
            entry(tr!("ui-song-info"), Run::Palette(Command::Act(Act::SongInfo))),
        ]),
        menu(tr!("window-mac-view"), vec![
            page(tr!("settings-home"), Page::Home),
            page(tr!("nav-explore"), Page::Explore),
            page(tr!("nav-playlists"), Page::Library(LibTab::Playlists)),
            page(tr!("nav-albums"), Page::Library(LibTab::Albums)),
            page(tr!("nav-artists"), Page::Library(LibTab::Artists)),
            page(tr!("nav-liked-songs"), Page::Library(LibTab::Songs)),
            None,
            entry(tr!("settings-lyrics"), Run::Palette(Command::Act(Act::Lyrics))),
            entry(tr!("ui-queue"), Run::Palette(Command::Act(Act::Queue))),
            None,
            setting(S::Themes),
            setting(S::Appearance),
        ]),
        menu(tr!("window-mac-playback"), vec![
            entry(tr!("settings-play-pause"), Run::Palette(Command::Act(Act::TogglePlay))),
            command_key("\u{F703}", entry(tr!("player-next-song"), Run::Palette(Command::Act(Act::Next)))),
            command_key("\u{F702}", entry(tr!("player-previous-song"), Run::Palette(Command::Act(Act::Prev)))),
            None,
            command_key("s", entry(tr!("ui-shuffle"), Run::Palette(Command::Act(Act::Shuffle)))),
            command_key("r", entry(tr!("ui-repeat"), Run::Palette(Command::Act(Act::Repeat)))),
            None,
            command_key("\u{F700}", entry(tr!("window-keyboard-volume-up"), Run::Volume(true))),
            command_key("\u{F701}", entry(tr!("window-keyboard-volume-down"), Run::Volume(false))),
            None,
            setting(S::Sound),
            setting(S::Equalizer),
        ]),
        menu(tr!("settings-account"), vec![setting(S::Account), setting(S::Connections)]),
        Menu {
            heading: tr!("window-mac-window"),
            window: true,
            entries: vec![
                native(tr!("window-minimize"), Native::Minimize, "m"),
                native(tr!("window-mac-zoom"), Native::Zoom, ""),
                native(tr!("window-mac-close"), Native::Close, "w"),
                None,
                option_key("m", entry(tr!("settings-mini-player"), Run::Palette(Command::Act(Act::Mini)))),
                option_key("f", entry(tr!("player-full-screen"), Run::Palette(Command::Act(Act::FullScreen)))),
                None,
                native(tr!("window-mac-front"), Native::BringToFront, ""),
            ],
        },
        menu(tr!("window-mac-help"), vec![setting(S::Shortcuts), setting(S::Advanced), setting(S::About)]),
    ]
}

/// A menu as `crate::macos` draws it; `None` is a separator.
pub struct Drawn {
    pub heading: &'static str,
    pub window: bool,
    pub entries: Vec<Option<DrawnItem>>,
}

pub struct DrawnItem {
    pub title: &'static str,
    pub key: &'static str,
    pub option: bool,
    pub native: Option<Native>,
}

pub fn layout() -> Vec<Drawn> {
    let draw = |item: Item| DrawnItem {
        title: item.title,
        key: item.key,
        option: item.option,
        native: match item.run {
            Run::Native(native) => Some(native),
            _ => None,
        },
    };
    menus()
        .into_iter()
        .map(|m| Drawn { heading: m.heading, window: m.window, entries: m.entries.into_iter().map(|e| e.map(draw)).collect() })
        .collect()
}

impl App {
    /// Run the item at `index`, counting every menu's entries in order.
    pub(super) fn run_menu_item(&mut self, ctx: &egui::Context, index: usize) {
        let Some(item) = menus().into_iter().flat_map(|m| m.entries).nth(index).flatten() else { return };
        match item.run {
            // AppKit's own: they never come here.
            Run::Native(_) => {}
            Run::Volume(up) => self.nudge_volume(up),
            Run::Palette(command) => {
                // Pages and panels need the full window; playback leaves it as it is.
                let shows = matches!(command, Command::Go(_) | Command::Setting(..))
                    || matches!(command, Command::Act(Act::Lyrics | Act::Queue | Act::FullScreen | Act::Album | Act::Artist | Act::SongInfo | Act::AddToPlaylist | Act::NewPlaylist | Act::Recognize));
                if shows {
                    if self.mini.target() {
                        self.mini.request(false);
                        ctx.request_repaint();
                    }
                    self.show_window(ctx);
                }
                run_command(self, ctx, command);
            }
        }
    }
}
