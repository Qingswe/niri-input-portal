//! Keyboard shortcut inhibition while input is captured.
//!
//! niri resolves its own key bindings before any client sees a key, so without
//! this the remote machine never receives combinations that niri also binds:
//! they run locally instead. `zwp_keyboard_shortcuts_inhibit_manager_v1` exists
//! for exactly this case (remote desktops and software KVMs). Binds marked
//! `allow-inhibiting=false`, such as the release escape hatch, still run locally.

use smithay_client_toolkit::{
    dispatch2::Dispatch2,
    reexports::client::{
        Connection, Dispatch, Proxy, QueueHandle,
        globals::{BindError, GlobalList},
        protocol::{wl_seat::WlSeat, wl_surface::WlSurface},
    },
};
use tracing::info;

use super::wayland_protocols::wp::keyboard_shortcuts_inhibit::zv1::client::{
    zwp_keyboard_shortcuts_inhibit_manager_v1::ZwpKeyboardShortcutsInhibitManagerV1,
    zwp_keyboard_shortcuts_inhibitor_v1::{self, ZwpKeyboardShortcutsInhibitorV1},
};

/// User data for the manager and inhibitor objects, which carry no state.
#[derive(Debug, Clone, Copy)]
pub struct InhibitData;

pub struct ShortcutsInhibitState {
    manager: ZwpKeyboardShortcutsInhibitManagerV1,
}

impl ShortcutsInhibitState {
    pub fn bind<D>(globals: &GlobalList, qh: &QueueHandle<D>) -> Result<Self, BindError>
    where
        D: Dispatch<ZwpKeyboardShortcutsInhibitManagerV1, InhibitData> + 'static,
    {
        let manager = globals.bind(qh, 1..=1, InhibitData)?;
        Ok(Self { manager })
    }

    /// Ask niri to pass its shortcuts through to `surface` while it has focus.
    /// The caller must destroy the returned inhibitor before requesting another
    /// one for the same surface and seat, which is a protocol error.
    pub fn inhibit<D>(
        &self,
        surface: &WlSurface,
        seat: &WlSeat,
        qh: &QueueHandle<D>,
    ) -> ZwpKeyboardShortcutsInhibitorV1
    where
        D: Dispatch<ZwpKeyboardShortcutsInhibitorV1, InhibitData> + 'static,
    {
        self.manager
            .inhibit_shortcuts(surface, seat, qh, InhibitData)
    }
}

impl Drop for ShortcutsInhibitState {
    fn drop(&mut self) {
        self.manager.destroy();
    }
}

impl<D> Dispatch2<ZwpKeyboardShortcutsInhibitManagerV1, D> for InhibitData {
    fn event(
        &self,
        _: &mut D,
        _: &ZwpKeyboardShortcutsInhibitManagerV1,
        _: <ZwpKeyboardShortcutsInhibitManagerV1 as Proxy>::Event,
        _: &Connection,
        _: &QueueHandle<D>,
    ) {
        // The manager has no events.
    }
}

impl<D> Dispatch2<ZwpKeyboardShortcutsInhibitorV1, D> for InhibitData {
    fn event(
        &self,
        _: &mut D,
        _: &ZwpKeyboardShortcutsInhibitorV1,
        event: <ZwpKeyboardShortcutsInhibitorV1 as Proxy>::Event,
        _: &Connection,
        _: &QueueHandle<D>,
    ) {
        match event {
            zwp_keyboard_shortcuts_inhibitor_v1::Event::Active => {
                info!("niri shortcuts inhibited for the capture");
            }
            zwp_keyboard_shortcuts_inhibitor_v1::Event::Inactive => {
                info!("niri shortcuts no longer inhibited");
            }
            _ => {}
        }
    }
}
