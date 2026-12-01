//! The running game's context for diagnostic reports and performance recordings.
use super::Game;
use serde_json::{Value, json};

impl Game<'_> {
    pub(super) fn diagnostic_context(&mut self) -> Value {
        let mut context = self.stats_view().json();
        context["focused"] = json!(self.focused);
        context["paused"] = json!(self.pause);
        context["resolution"] = self
            .renderer
            .as_ref()
            .map(|r| json!([r.config.width, r.config.height]))
            .unwrap_or(Value::Null);
        if let Some(r) = &self.renderer {
            context["driver"] = json!({"name":r.info.driver,"details":r.info.driver_info,"vendor":r.info.vendor,"device":r.info.device});
            context["graphics_features"] = json!(format!("{:?}", r.device.features()));
            context["graphics_limits"] = json!(format!("{:?}", r.device.limits()));
        }
        context["runtime"] = json!({"simulation_distance":self.settings.simulation_distance,
            "fps_limit":self.framerate_limit(), "in_world":self.player.is_some(),
            "playing_screen":self.screen == super::Screen::Playing,"idle_seconds":self.last_input.elapsed().as_secs(),
            "underwater":self.ambience.was_underwater(),"mobs":self.mobs.len(),"particles":self.particles.len(),
            "dirty_light":self.world.dirty_light.len(),"remote_backlog":self.remote_backlog(),
            "streaming":self.streaming.stages().into_iter().collect::<std::collections::BTreeMap<_,_>>()});
        if let Some(r) = &self.renderer {
            let [arena, vertices] = r.section_vertex_bytes();
            context["renderer"] = json!({"present":format!("{:?}",r.config.present_mode),
                "wait_ms":r.last_wait.as_secs_f32()*1000.0,"resident_sections":r.resident_sections(),
                "uploaded_bytes_total":r.uploaded_bytes,"arena_bytes":arena,"section_vertex_bytes":vertices,
                "gpu_timestamp_supported":r.device.features().contains(wgpu::Features::TIMESTAMP_QUERY)});
        }
        context
    }

    #[cfg(target_os = "android")]
    pub(super) fn diagnostic_heartbeat(&self) {
        let phase = if !self.focused {
            "background"
        } else if self.rest_loader.is_some() || self.pending_entry.is_some() {
            "world_loading"
        } else if self.title.is_some() {
            "title"
        } else {
            "in_world"
        };
        crate::diagnostics::heartbeat(phase, || {
            json!({"focused":self.focused,"paused":self.pause,
            "gpu":self.renderer.as_ref().map(|r|r.info.name.clone()),
            "backend":self.renderer.as_ref().map(|r|format!("{:?}",r.info.backend))})
        });
    }
}
