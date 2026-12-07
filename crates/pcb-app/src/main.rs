#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod config;
mod i18n;
mod recent;
mod theme;
mod view;

use gpui::{
    App, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, WindowBounds, WindowOptions, actions,
    prelude::*, px, size,
};
use gpui_component::{Root, Theme, TitleBar};
use gpui_platform::application;

use crate::assets::Assets;
use crate::view::MainView;

rust_i18n::i18n!("locales", fallback = "en");

actions!(pcb_app, [Quit]);

const APP_NAME: &str = "PoE Currency Blocker";

fn main() {
    application().with_assets(Assets).run(|cx: &mut App| {
        gpui_component::init(cx);
        i18n::init();
        theme::init(cx);
        if cfg!(target_os = "macos") {
            init_menus(cx);
        }
        let bounds = Bounds::centered(None, size(px(460.), px(400.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(APP_NAME.into()),
                ..TitleBar::title_bar_options()
            }),
            // gpui-fast drags app-owned title bars from a stale event, so moves randomly fail on macOS.
            app_owns_titlebar_drag: false,
            ..TitleBar::window_options()
        };
        let opened = cx.open_window(options, |window, cx| {
            Theme::sync_system_appearance(Some(window), cx);
            window
                .observe_window_appearance(|window, cx| {
                    Theme::sync_system_appearance(Some(window), cx);
                })
                .detach();
            let view = cx.new(|cx| MainView::new(window, cx));
            cx.new(|cx| Root::new(view, window, cx))
        });
        if let Err(err) = opened {
            eprintln!("failed to open window: {err:#}");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
}

/// Without a main menu, macOS keeps showing the previous app's menu bar.
fn init_menus(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    set_menus(cx);
}

/// Sets the macOS main menu in the current language.
fn set_menus(cx: &mut App) {
    if cfg!(target_os = "macos") {
        cx.set_menus([Menu::new(APP_NAME).items([MenuItem::action(i18n::quit(APP_NAME), Quit)])]);
    }
}
