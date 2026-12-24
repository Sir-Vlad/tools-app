//! Schermi collegati e finestre che li coprono, con il protocollo layer-shell:
//! stanno sopra tutto, pannelli e finestre a schermo intero compresi.

use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind, PointerHandler};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::{Shm, ShmHandler, slot::SlotPool};
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};
use tools_core::{Error, Result};
use wayland_client::globals::GlobalList;
use wayland_client::protocol::{wl_output, wl_pointer, wl_seat, wl_shm, wl_surface};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::viewporter::client::{
    wp_viewport::{self, WpViewport},
    wp_viewporter::{self, WpViewporter},
};

use crate::Screen;

/// Una finestra che copre uno schermo: nera, o trasparente mentre si cerca il
/// mouse
struct Cover {
    output: wl_output::WlOutput,
    layer: LayerSurface,
    viewport: WpViewport,
    black: bool,
    /// Data dal compositor: prima non si può disegnare
    size: Option<(i32, i32)>,
}

impl Drop for Cover {
    fn drop(&mut self) {
        // prima della sua superficie, che si distrugge con `layer`
        self.viewport.destroy();
    }
}

pub(crate) struct Screens {
    registry_state: RegistryState,
    output_state: OutputState,
    seat_state: SeatState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shm: Shm,
    pool: SlotPool,
    viewporter: WpViewporter,
    qh: QueueHandle<Self>,
    pointers: Vec<(wl_seat::WlSeat, wl_pointer::WlPointer)>,
    covers: Vec<Cover>,
    /// Dove il puntatore è entrato in una finestra trasparente
    pointed: Option<wl_output::WlOutput>,
}

impl Screens {
    pub(crate) fn new(globals: &GlobalList, qh: &QueueHandle<Self>) -> Result<Self> {
        let shm = Shm::bind(globals, qh).map_err(host)?;
        Ok(Self {
            registry_state: RegistryState::new(globals),
            output_state: OutputState::new(globals, qh),
            seat_state: SeatState::new(globals, qh),
            compositor: CompositorState::bind(globals, qh).map_err(host)?,
            layer_shell: LayerShell::bind(globals, qh).map_err(host)?,
            pool: SlotPool::new(4, &shm).map_err(host)?,
            shm,
            viewporter: globals.bind(qh, 1..=1, ()).map_err(host)?,
            qh: qh.clone(),
            pointers: Vec::new(),
            covers: Vec::new(),
            pointed: None,
        })
    }

    pub(crate) fn list(&self) -> Vec<Screen> {
        let mut screens: Vec<_> = self
            .output_state
            .outputs()
            .filter_map(|output| {
                let info = self.output_state.info(&output)?;
                let id = info.name?;
                let label = format!("{} {}", info.make, info.model).trim().to_owned();
                Some(Screen {
                    label: if label.is_empty() { id.clone() } else { label },
                    id,
                    dark: self.is_dark(&output),
                    position: info.logical_position.unwrap_or(info.location),
                    // senza dimensioni la pagina disegna comunque uno schermo
                    size: info.logical_size.unwrap_or((1920, 1080)),
                })
            })
            .collect();
        screens.sort_by(|a, b| a.id.cmp(&b.id));
        screens
    }

    fn is_dark(&self, output: &wl_output::WlOutput) -> bool {
        self.covers.iter().any(|c| c.black && c.output == *output)
    }

    fn find(&self, id: &str) -> Option<wl_output::WlOutput> {
        self.output_state.outputs().find(|o| {
            self.output_state
                .info(o)
                .is_some_and(|i| i.name.as_deref() == Some(id))
        })
    }

    /// Finestre trasparenti su tutti gli schermi: il compositor dice in quale
    /// entra il puntatore, che su Wayland non si può leggere altrimenti
    pub(crate) fn look_for_pointer(&mut self) {
        self.pointed = None;
        let outputs: Vec<_> = self.output_state.outputs().collect();
        for output in outputs {
            self.cover(output, false);
        }
    }

    pub(crate) fn pointed(&self) -> Option<String> {
        self.output_state.info(self.pointed.as_ref()?)?.name
    }

    /// Nero ovunque tranne che su `lit`
    pub(crate) fn darken_except(&mut self, lit: &str) -> Result<()> {
        let lit = self.find(lit);
        self.covers.retain(|c| Some(&c.output) != lit.as_ref());
        for cover in &mut self.covers {
            cover.black = true;
            draw(cover, &mut self.pool)?;
        }
        Ok(())
    }

    pub(crate) fn set(&mut self, id: &str, dark: bool) -> Result<()> {
        let output = self
            .find(id)
            .ok_or_else(|| Error::Host(format!("lo schermo {id} non è collegato")))?;
        if !dark {
            self.covers.retain(|c| c.output != output);
        } else if !self.is_dark(&output) {
            if self
                .output_state
                .outputs()
                .filter(|o| !self.is_dark(o))
                .count()
                == 1
            {
                return Err(Error::Host("almeno uno schermo deve restare acceso".into()));
            }
            self.cover(output, true);
        }
        Ok(())
    }

    pub(crate) fn clear(&mut self) {
        self.covers.clear();
    }

    /// Nessuno schermo illuminato: è stato scollegato quello che lo era
    pub(crate) fn all_dark(&self) -> bool {
        !self.covers.is_empty() && self.output_state.outputs().all(|o| self.is_dark(&o))
    }

    fn cover(&mut self, output: wl_output::WlOutput, black: bool) {
        let surface = self.compositor.create_surface(&self.qh);
        let viewport = self.viewporter.get_viewport(&surface, &self.qh, ());
        let layer = self.layer_shell.create_layer_surface(
            &self.qh,
            surface,
            Layer::Overlay,
            Some("tools-cinema-mode"),
            Some(&output),
        );
        layer.set_anchor(Anchor::all());
        // anche sotto i pannelli, senza spostarli
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        // si disegna alla risposta del compositor, in `configure`
        layer.commit();
        self.covers.push(Cover {
            output,
            layer,
            viewport,
            black,
            size: None,
        });
    }
}

/// Un solo pixel, che il compositor allarga a tutto lo schermo
fn draw(cover: &Cover, pool: &mut SlotPool) -> Result<()> {
    let Some((width, height)) = cover.size else {
        return Ok(());
    };
    let (buffer, canvas) = pool
        .create_buffer(1, 1, 4, wl_shm::Format::Argb8888)
        .map_err(host)?;
    let argb: u32 = if cover.black { 0xff00_0000 } else { 0 };
    // il pool arrotonda la dimensione: si scrive solo il primo pixel
    for (byte, value) in canvas.iter_mut().zip(argb.to_le_bytes()) {
        *byte = value;
    }
    cover.viewport.set_destination(width, height);
    let surface = cover.layer.wl_surface();
    buffer.attach_to(surface).map_err(host)?;
    surface.damage_buffer(0, 0, 1, 1);
    cover.layer.commit();
    Ok(())
}

pub(crate) fn host(e: impl std::fmt::Display) -> Error {
    Error::Host(e.to_string())
}

impl LayerShellHandler for Screens {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        self.covers.retain(|c| c.layer != *layer);
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        let Some(cover) = self.covers.iter_mut().find(|c| c.layer == *layer) else {
            return;
        };
        let (width, height) = configure.new_size;
        cover.size = i32::try_from(width)
            .ok()
            .zip(i32::try_from(height).ok())
            .filter(|(w, h)| *w > 0 && *h > 0);
        if let Err(e) = draw(cover, &mut self.pool) {
            log::error!("cinema mode, schermo non oscurato: {e}");
        }
    }
}

impl PointerHandler for Screens {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            let PointerEventKind::Enter { serial } = event.kind else {
                continue;
            };
            let cover = self
                .covers
                .iter()
                .find(|c| *c.layer.wl_surface() == event.surface);
            if let Some(cover) = cover {
                self.pointed = Some(cover.output.clone());
                // senza immagine il puntatore è nascosto
                pointer.set_cursor(serial, None, 0, 0);
            }
        }
    }
}

impl SeatHandler for Screens {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer {
            match self.seat_state.get_pointer(qh, &seat) {
                Ok(pointer) => self.pointers.push((seat, pointer)),
                Err(e) => log::warn!("cinema mode, puntatore: {e}"),
            }
        }
    }

    fn remove_capability(
        &mut self,
        conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer {
            self.remove_seat(conn, qh, seat);
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, seat: wl_seat::WlSeat) {
        for (_, pointer) in self.pointers.extract_if(.., |(s, _)| *s == seat) {
            pointer.release();
        }
    }
}

impl OutputHandler for Screens {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}

    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}

    fn output_destroyed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.covers.retain(|c| c.output != output);
    }
}

impl CompositorHandler for Screens {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: i32,
    ) {
    }

    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }

    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}

    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl ShmHandler for Screens {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl Dispatch<WpViewporter, ()> for Screens {
    fn event(
        _: &mut Self,
        _: &WpViewporter,
        _: wp_viewporter::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // il protocollo non ha eventi
    }
}

impl Dispatch<WpViewport, ()> for Screens {
    fn event(
        _: &mut Self,
        _: &WpViewport,
        _: wp_viewport::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // il protocollo non ha eventi
    }
}

delegate_registry!(Screens);
delegate_dispatch2!(Screens);

impl ProvidesRegistryState for Screens {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}
