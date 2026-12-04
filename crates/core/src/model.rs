use serde::{Deserialize, Serialize};

use crate::ipc::AppAction;

pub const LISTEN_TARGET_DEFAULT_OUTPUT: &str = "__default_output__";
pub const LISTEN_TARGET_COMMS_OUTPUT: &str = "__comms_output__";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeviceFlow {
    Output,
    Input,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RightClickAction {
    #[default]
    Menu,
    Flyout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnhancementLayer {
    SysFx,
    Advanced,
    Spatial,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EnhancementsState {
    pub sys_fx_enabled: bool,
    pub advanced_enabled: bool,
    pub spatial_sound_enabled: bool,
    #[serde(default)]
    pub previous_spatial_format: Option<String>,
}

impl EnhancementsState {
    pub fn any_enabled(&self) -> bool {
        self.sys_fx_enabled || self.advanced_enabled || self.spatial_sound_enabled
    }

    pub fn disable_all(&mut self) {
        self.sys_fx_enabled = false;
        self.advanced_enabled = false;
        self.spatial_sound_enabled = false;
    }

    pub fn all_disabled() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ListenConfig {
    pub enabled: bool,
    pub target_device_id: Option<String>,
}

impl ListenConfig {
    pub fn is_actively_routing(&self) -> bool {
        self.enabled && self.target_device_id.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub flow: DeviceFlow,
    pub volume: u8,
    pub muted: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub disabled: bool,
    pub enhancements: EnhancementsState,
    #[serde(default)]
    pub previous_enhancements: Option<EnhancementsState>,
    pub listen: Option<ListenConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub device_id: String,
    pub volume: u8,
    pub muted: bool,
    pub enhancements: EnhancementsState,
    pub listen: Option<ListenConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoleAssignments {
    pub default_output_id: String,
    pub comms_output_id: String,
    pub default_input_id: String,
    pub comms_input_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub flow: DeviceFlow,
    pub name: String,
    pub subtitle: String,
}

impl DeviceIdentity {
    pub fn from_device(device: &AudioDevice) -> Self {
        Self {
            flow: device.flow,
            name: device.name.clone(),
            subtitle: device.subtitle.clone(),
        }
    }

    pub fn matches_device_exact(&self, device: &AudioDevice) -> bool {
        identities_match_exact(
            self.flow,
            &self.name,
            &self.subtitle,
            device.flow,
            &device.name,
            &device.subtitle,
        )
    }

    pub fn matches_device_normalized(&self, device: &AudioDevice) -> bool {
        identities_match_normalized(
            self.flow,
            &self.name,
            &self.subtitle,
            device.flow,
            &device.name,
            &device.subtitle,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoleIdentities {
    #[serde(default)]
    pub default_output: Option<DeviceIdentity>,
    #[serde(default)]
    pub comms_output: Option<DeviceIdentity>,
    #[serde(default)]
    pub default_input: Option<DeviceIdentity>,
    #[serde(default)]
    pub comms_input: Option<DeviceIdentity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RememberedDevice {
    pub id: String,
    pub flow: DeviceFlow,
    pub name: String,
    pub subtitle: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub previous_enhancements: Option<EnhancementsState>,
    #[serde(default)]
    pub previous_spatial_format: Option<String>,
    #[serde(default)]
    pub listen: Option<ListenConfig>,
}

impl RememberedDevice {
    pub fn from_device(device: &AudioDevice) -> Self {
        Self {
            id: device.id.clone(),
            flow: device.flow,
            name: device.name.clone(),
            subtitle: device.subtitle.clone(),
            pinned: device.pinned,
            previous_enhancements: device.previous_enhancements.clone(),
            previous_spatial_format: device.enhancements.previous_spatial_format.clone(),
            listen: device.listen.clone(),
        }
    }

    pub fn matches_device_exact(&self, device: &AudioDevice) -> bool {
        identities_match_exact(
            self.flow,
            &self.name,
            &self.subtitle,
            device.flow,
            &device.name,
            &device.subtitle,
        )
    }

    pub fn matches_device_normalized(&self, device: &AudioDevice) -> bool {
        identities_match_normalized(
            self.flow,
            &self.name,
            &self.subtitle,
            device.flow,
            &device.name,
            &device.subtitle,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioProfile {
    pub id: String,
    pub name: String,
    pub roles: RoleAssignments,
    pub device_settings: Vec<DeviceSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppState {
    pub lock_enabled: bool,
    pub theme: ThemeMode,
    #[serde(default)]
    pub separate_comms_role: bool,
    #[serde(default)]
    pub right_click_action: RightClickAction,
    #[serde(default)]
    pub run_on_startup: bool,
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(default)]
    pub staged_update_version: Option<String>,
    #[serde(default)]
    pub auto_disable_enhancements: bool,
    #[serde(default)]
    pub auto_disable_unused_devices: bool,
    pub active_profile_id: Option<String>,
    pub roles: RoleAssignments,
    #[serde(default)]
    pub role_identities: RoleIdentities,
    pub devices: Vec<AudioDevice>,
    #[serde(default)]
    pub remembered_devices: Vec<RememberedDevice>,
    pub profiles: Vec<AudioProfile>,
}

fn default_true() -> bool {
    true
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            lock_enabled: true,
            theme: ThemeMode::Dark,
            separate_comms_role: false,
            right_click_action: RightClickAction::default(),
            run_on_startup: false,
            auto_update: true,
            staged_update_version: None,
            auto_disable_enhancements: false,
            auto_disable_unused_devices: false,
            active_profile_id: None,
            roles: RoleAssignments::default(),
            role_identities: RoleIdentities::default(),
            devices: Vec::new(),
            remembered_devices: Vec::new(),
            profiles: Vec::new(),
        }
    }
}

impl AppState {
    pub fn apply_action(&mut self, action: &AppAction) {
        match action {
            AppAction::SetLockEnabled(enabled) => self.lock_enabled = *enabled,
            AppAction::SetTheme(theme) => self.theme = *theme,
            AppAction::SetSeparateCommsRole(enabled) => {
                self.separate_comms_role = *enabled;
                if !*enabled {
                    self.unify_comms_roles();
                    self.sync_auto_disabled_flags();
                }
            }
            AppAction::SetRightClickAction(right_click) => self.right_click_action = *right_click,
            AppAction::SetRunOnStartup(enabled) => self.run_on_startup = *enabled,
            AppAction::SetAutoUpdate(enabled) => self.auto_update = *enabled,
            AppAction::CheckForUpdatesNow | AppAction::ApplyStagedUpdateNow => {}
            AppAction::SetAutoDisableEnhancements(enabled) => {
                self.set_auto_disable_enhancements(*enabled);
            }
            AppAction::ReenableAllEnhancements => self.reenable_all_enhancements(),
            AppAction::SetAutoDisableUnusedDevices(enabled) => {
                self.set_auto_disable_unused_devices(*enabled);
            }
            AppAction::SetDeviceDisabled {
                device_id,
                disabled,
            } => {
                if !self.auto_disable_unused_devices {
                    self.set_device_disabled(device_id, *disabled);
                }
            }
            AppAction::ReenableAllDevices => self.reenable_all_devices(),
            AppAction::SetDefault { flow, device_id } => self.set_default(*flow, device_id),
            AppAction::SetComms { flow, device_id } => self.set_comms(*flow, device_id),
            AppAction::SetVolume { device_id, volume } => self.set_volume(device_id, *volume),
            AppAction::ToggleMute { device_id } => self.toggle_mute(device_id),
            AppAction::SetMute { device_id, muted } => self.set_mute(device_id, *muted),
            AppAction::SetEnhancementsDisabled {
                device_id,
                disabled,
            } => self.set_enhancements_disabled(device_id, *disabled),
            AppAction::ToggleDevicePin { device_id } => self.toggle_device_pin(device_id),
            AppAction::SetDevicePinned { device_id, pinned } => {
                self.set_device_pinned(device_id, *pinned);
            }
            AppAction::SetListenEnabled { device_id, enabled } => {
                self.set_listen_enabled(device_id, *enabled);
            }
            AppAction::SetListenTarget {
                device_id,
                target_device_id,
            } => self.set_listen_target(device_id, target_device_id.clone()),
            AppAction::ApplyProfile { profile_id } => {
                self.apply_profile(profile_id);
            }
            AppAction::SaveProfile { name } => {
                self.save_current_as_profile(name);
            }
            AppAction::DeleteProfile { profile_id } => {
                self.delete_profile(profile_id);
            }
        }
    }

    pub fn reconcile_live_devices(
        &mut self,
        mut live_devices: Vec<AudioDevice>,
        live_roles: RoleAssignments,
    ) {
        // Step A: Capture existing state (including upgraded v0.1.0 entries) before replacing self.devices.
        self.sync_memory_from_current_state();
        let prev_devices = std::mem::take(&mut self.devices);
        let has_real_devices = live_devices.iter().any(|d| d.id.starts_with('{'));

        // Restore cached volume/mute for disabled devices on exact ID match.
        for device in &mut live_devices {
            if device.disabled
                && let Some(prev) = prev_devices.iter().find(|d| d.id == device.id)
            {
                device.volume = prev.volume;
                device.muted = prev.muted;
            }
        }

        // Step B: Match live devices against remembered_devices in 3 prioritized passes.
        let mut matched_live = vec![false; live_devices.len()];
        let mut matched_mem = vec![false; self.remembered_devices.len()];
        let mut id_remaps: Vec<(String, String)> = Vec::new();
        let comms_output_id = self.roles.comms_output_id.clone();

        // Pass 1: Exact ID match.
        for (li, device) in live_devices.iter_mut().enumerate() {
            if let Some((mi, mem)) = self
                .remembered_devices
                .iter_mut()
                .enumerate()
                .find(|(mi, m)| !matched_mem[*mi] && m.id == device.id && m.flow == device.flow)
            {
                apply_remembered_metadata(device, mem, &comms_output_id);
                matched_live[li] = true;
                matched_mem[mi] = true;
            }
        }

        // Pass 2: Exact (flow, name, subtitle) match when mem.id is absent from live_devices.
        for (mi, mem) in self.remembered_devices.iter_mut().enumerate() {
            if matched_mem[mi]
                || mem.id.is_empty()
                || (has_real_devices && !mem.id.starts_with('{'))
                || live_devices.iter().any(|d| d.id == mem.id)
            {
                continue;
            }
            if let Some((li, device)) = live_devices
                .iter_mut()
                .enumerate()
                .find(|(li, d)| !matched_live[*li] && mem.matches_device_exact(d))
            {
                let old_id = mem.id.clone();
                apply_remembered_metadata(device, mem, &comms_output_id);
                push_id_remap(&mut id_remaps, old_id, device.id.clone());
                matched_live[li] = true;
                matched_mem[mi] = true;
            }
        }

        // Pass 3: Normalized USB-prefix (flow, name, subtitle) match when mem.id is absent from live_devices.
        for (mi, mem) in self.remembered_devices.iter_mut().enumerate() {
            if matched_mem[mi]
                || mem.id.is_empty()
                || (has_real_devices && !mem.id.starts_with('{'))
                || live_devices.iter().any(|d| d.id == mem.id)
            {
                continue;
            }
            if let Some((li, device)) = live_devices
                .iter_mut()
                .enumerate()
                .find(|(li, d)| !matched_live[*li] && mem.matches_device_normalized(d))
            {
                let old_id = mem.id.clone();
                apply_remembered_metadata(device, mem, &comms_output_id);
                push_id_remap(&mut id_remaps, old_id, device.id.clone());
                matched_live[li] = true;
                matched_mem[mi] = true;
            }
        }

        // Step C: Replace live device list.
        self.devices = live_devices;

        // Step D: Reconcile all 4 roles with ID-first, remap, then identity fallback.
        let prev_roles = self.roles.clone();
        let prev_identities = self.role_identities.clone();

        let (default_output_id, default_output_ident) = self.reconcile_role_with_identity(
            DeviceFlow::Output,
            &prev_roles.default_output_id,
            prev_identities.default_output.as_ref(),
            &live_roles.default_output_id,
            &mut id_remaps,
        );
        let (comms_output_id, comms_output_ident) = self.reconcile_role_with_identity(
            DeviceFlow::Output,
            &prev_roles.comms_output_id,
            prev_identities.comms_output.as_ref(),
            &live_roles.comms_output_id,
            &mut id_remaps,
        );
        let (default_input_id, default_input_ident) = self.reconcile_role_with_identity(
            DeviceFlow::Input,
            &prev_roles.default_input_id,
            prev_identities.default_input.as_ref(),
            &live_roles.default_input_id,
            &mut id_remaps,
        );
        let (comms_input_id, comms_input_ident) = self.reconcile_role_with_identity(
            DeviceFlow::Input,
            &prev_roles.comms_input_id,
            prev_identities.comms_input.as_ref(),
            &live_roles.comms_input_id,
            &mut id_remaps,
        );

        self.roles = RoleAssignments {
            default_output_id,
            comms_output_id,
            default_input_id,
            comms_input_id,
        };
        self.role_identities = RoleIdentities {
            default_output: default_output_ident,
            comms_output: comms_output_ident,
            default_input: default_input_ident,
            comms_input: comms_input_ident,
        };

        // Step E: Unify comms roles & identities when separate_comms_role is disabled.
        if !self.separate_comms_role {
            self.unify_comms_roles();
        }

        // Step F: Remap changed device IDs across profiles, devices, and remembered_devices.
        if !id_remaps.is_empty() {
            for profile in &mut self.profiles {
                remap_id_in_place(&mut profile.roles.default_output_id, &id_remaps);
                remap_id_in_place(&mut profile.roles.comms_output_id, &id_remaps);
                remap_id_in_place(&mut profile.roles.default_input_id, &id_remaps);
                remap_id_in_place(&mut profile.roles.comms_input_id, &id_remaps);
                for snapshot in &mut profile.device_settings {
                    remap_id_in_place(&mut snapshot.device_id, &id_remaps);
                    remap_listen_target(&mut snapshot.listen, &id_remaps);
                }
            }
            for device in &mut self.devices {
                remap_listen_target(&mut device.listen, &id_remaps);
            }
            for mem in &mut self.remembered_devices {
                remap_listen_target(&mut mem.listen, &id_remaps);
            }
        }

        for device in &self.devices {
            sync_remembered_device_entry(&mut self.remembered_devices, device, &self.roles);
        }

        if has_real_devices {
            self.remembered_devices
                .retain(|mem| !is_mock_device_id(&mem.id));
            if !self.profiles.is_empty() && self.profiles.iter().all(is_mock_only_profile) {
                self.profiles.clear();
                self.active_profile_id = None;
            }
        }

        dedup_remembered_devices(&mut self.remembered_devices);
    }

    pub fn set_device_audio_state(&mut self, device_id: &str, volume: u8, muted: bool) -> bool {
        let clamped = volume.min(100);
        let Some(device) = self.device_mut(device_id) else {
            return false;
        };
        if device.volume == clamped && device.muted == muted {
            return false;
        }
        device.volume = clamped;
        device.muted = muted;
        true
    }

    pub fn set_device_enhancements(
        &mut self,
        device_id: &str,
        mut enhancements: EnhancementsState,
    ) -> bool {
        let Some(device) = self.device_mut(device_id) else {
            return false;
        };
        if enhancements.previous_spatial_format.is_none() {
            enhancements.previous_spatial_format =
                device.enhancements.previous_spatial_format.clone();
        }
        if device.enhancements == enhancements {
            return false;
        }
        device.enhancements = enhancements;
        true
    }

    pub fn record_previous_spatial_format(&mut self, device_id: &str, format: String) -> bool {
        let Some(device) = self.device_mut(device_id) else {
            return false;
        };
        if device.enhancements.previous_spatial_format.is_some() {
            return false;
        }
        device.enhancements.previous_spatial_format = Some(format);
        true
    }

    pub fn clear_previous_spatial_format(&mut self, device_id: &str) -> bool {
        let Some(device) = self.device_mut(device_id) else {
            return false;
        };
        if device.enhancements.previous_spatial_format.is_none() {
            return false;
        }
        device.enhancements.previous_spatial_format = None;
        true
    }

    pub fn set_device_listen(&mut self, device_id: &str, listen: ListenConfig) -> bool {
        let Some(device) = self.device_mut(device_id) else {
            return false;
        };
        if device.flow != DeviceFlow::Input || device.listen.as_ref() == Some(&listen) {
            return false;
        }
        device.listen = Some(listen);
        true
    }

    pub fn device(&self, device_id: &str) -> Option<&AudioDevice> {
        self.devices.iter().find(|d| d.id == device_id)
    }

    pub fn has_device_with_flow(&self, flow: DeviceFlow, device_id: &str) -> bool {
        self.devices
            .iter()
            .any(|d| d.id == device_id && d.flow == flow)
    }

    pub fn set_default(&mut self, flow: DeviceFlow, device_id: &str) {
        if !self.has_device_with_flow(flow, device_id) {
            return;
        }
        match flow {
            DeviceFlow::Output => {
                self.roles.default_output_id = device_id.to_string();
                if !self.separate_comms_role {
                    self.roles.comms_output_id = device_id.to_string();
                }
            }
            DeviceFlow::Input => {
                self.roles.default_input_id = device_id.to_string();
                if !self.separate_comms_role {
                    self.roles.comms_input_id = device_id.to_string();
                }
            }
        }
        if let Some(device) = self.device_mut(device_id) {
            device.disabled = false;
        }
        self.sync_role_identities_from_devices();
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn set_comms(&mut self, flow: DeviceFlow, device_id: &str) {
        if !self.separate_comms_role || !self.has_device_with_flow(flow, device_id) {
            return;
        }
        match flow {
            DeviceFlow::Output => self.roles.comms_output_id = device_id.to_string(),
            DeviceFlow::Input => self.roles.comms_input_id = device_id.to_string(),
        }
        if let Some(device) = self.device_mut(device_id) {
            device.disabled = false;
        }
        self.sync_role_identities_from_devices();
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn set_volume(&mut self, device_id: &str, volume: u8) {
        if let Some(device) = self.device_mut(device_id) {
            device.volume = volume.min(100);
        }
    }

    pub fn toggle_mute(&mut self, device_id: &str) {
        if let Some(device) = self.device_mut(device_id) {
            device.muted = !device.muted;
        }
    }

    pub fn set_mute(&mut self, device_id: &str, muted: bool) {
        if let Some(device) = self.device_mut(device_id) {
            device.muted = muted;
        }
    }

    pub fn are_active_mics_muted(&self) -> bool {
        let mut active = self.devices.iter().filter(|d| {
            d.flow == DeviceFlow::Input
                && (d.id == self.roles.default_input_id || d.id == self.roles.comms_input_id)
        });
        let Some(first) = active.next() else {
            return false;
        };
        first.muted && active.all(|d| d.muted)
    }

    pub fn toggle_active_mics_mute(&mut self) -> bool {
        let target_muted = !self.are_active_mics_muted();
        for device in &mut self.devices {
            if device.flow == DeviceFlow::Input
                && (device.id == self.roles.default_input_id
                    || device.id == self.roles.comms_input_id)
            {
                device.muted = target_muted;
            }
        }
        target_muted
    }

    pub fn toggle_device_pin(&mut self, device_id: &str) {
        if let Some(device) = self.device_mut(device_id) {
            device.pinned = !device.pinned;
        }
        self.sync_remembered_device_by_id(device_id);
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn set_device_pinned(&mut self, device_id: &str, pinned: bool) {
        if let Some(device) = self.device_mut(device_id) {
            device.pinned = pinned;
        }
        self.sync_remembered_device_by_id(device_id);
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn is_device_in_use(&self, device: &AudioDevice) -> bool {
        if device.pinned || self.is_default(device) || self.is_comms(device) {
            return true;
        }
        if device.flow == DeviceFlow::Output {
            return self.devices.iter().any(|input| {
                input.flow == DeviceFlow::Input
                    && !input.disabled
                    && input.listen.as_ref().is_some_and(|listen| {
                        listen.enabled
                            && listen.target_device_id.as_deref() == Some(device.id.as_str())
                    })
            });
        }
        false
    }

    pub fn sync_auto_disabled_flags(&mut self) {
        if !self.auto_disable_unused_devices {
            return;
        }

        let active_listen_targets: Vec<String> = self
            .devices
            .iter()
            .filter(|device| {
                device.flow == DeviceFlow::Input
                    && (device.pinned || self.is_default(device) || self.is_comms(device))
            })
            .filter_map(|device| device.listen.as_ref())
            .filter(|listen| listen.enabled)
            .filter_map(|listen| listen.target_device_id.clone())
            .collect();

        let in_use_flags: Vec<bool> = self
            .devices
            .iter()
            .map(|device| {
                device.pinned
                    || self.is_default(device)
                    || self.is_comms(device)
                    || (device.flow == DeviceFlow::Output
                        && active_listen_targets.iter().any(|id| id == &device.id))
            })
            .collect();

        for (device, in_use) in self.devices.iter_mut().zip(in_use_flags) {
            device.disabled = !in_use;
        }
    }

    pub fn set_device_disabled(&mut self, device_id: &str, disabled: bool) -> bool {
        let Some(flow) = self.device(device_id).map(|d| d.flow) else {
            return false;
        };
        if disabled {
            let Some(replacement_id) = self
                .devices
                .iter()
                .find(|d| d.flow == flow && d.id != device_id && !d.disabled)
                .map(|d| d.id.clone())
            else {
                return false;
            };
            if let Some(device) = self.device_mut(device_id) {
                device.disabled = true;
            }
            match flow {
                DeviceFlow::Output => {
                    if self.roles.default_output_id == device_id {
                        self.roles.default_output_id = replacement_id.clone();
                    }
                    if self.roles.comms_output_id == device_id {
                        self.roles.comms_output_id = replacement_id;
                    }
                }
                DeviceFlow::Input => {
                    if self.roles.default_input_id == device_id {
                        self.roles.default_input_id = replacement_id.clone();
                    }
                    if self.roles.comms_input_id == device_id {
                        self.roles.comms_input_id = replacement_id;
                    }
                }
            }
            self.sync_role_identities_from_devices();
        } else if let Some(device) = self.device_mut(device_id) {
            device.disabled = false;
        }
        true
    }

    pub fn set_auto_disable_unused_devices(&mut self, enabled: bool) {
        self.auto_disable_unused_devices = enabled;
        if enabled {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn reenable_all_devices(&mut self) {
        for device in &mut self.devices {
            device.disabled = false;
        }
    }

    pub fn disable_all_enhancements(&mut self, device_id: &str) {
        if let Some(device) = self.device_mut(device_id) {
            device.enhancements.disable_all();
        }
    }

    pub fn set_enhancements_disabled(&mut self, device_id: &str, disabled: bool) {
        if let Some(device) = self.device_mut(device_id) {
            if disabled {
                disable_enhancements_preserving_undo(device);
            } else {
                reenable_enhancements_from_undo(device);
            }
        }
    }

    pub fn set_auto_disable_enhancements(&mut self, enabled: bool) {
        self.auto_disable_enhancements = enabled;
        if enabled {
            for device in &mut self.devices {
                disable_enhancements_preserving_undo(device);
            }
        }
    }

    pub fn reenable_all_enhancements(&mut self) {
        for device in &mut self.devices {
            if device.disabled {
                continue;
            }
            reenable_enhancements_from_undo(device);
        }
    }

    pub fn are_enhancements_disabled(&self, device: &AudioDevice) -> bool {
        !device.enhancements.any_enabled()
    }

    pub fn set_enhancement_flag(&mut self, device_id: &str, layer: EnhancementLayer, enabled: bool) {
        if let Some(device) = self.device_mut(device_id) {
            match layer {
                EnhancementLayer::SysFx => device.enhancements.sys_fx_enabled = enabled,
                EnhancementLayer::Advanced => device.enhancements.advanced_enabled = enabled,
                EnhancementLayer::Spatial => device.enhancements.spatial_sound_enabled = enabled,
            }
        }
    }

    pub fn set_listen_enabled(&mut self, device_id: &str, enabled: bool) {
        if let Some(device) = self.device_mut(device_id)
            && device.flow == DeviceFlow::Input
        {
            let listen = device.listen.get_or_insert_with(ListenConfig::default);
            listen.enabled = enabled;
        }
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn set_listen_target(&mut self, device_id: &str, target_device_id: Option<String>) {
        if let Some(device) = self.device_mut(device_id)
            && device.flow == DeviceFlow::Input
        {
            let listen = device.listen.get_or_insert_with(ListenConfig::default);
            listen.target_device_id = target_device_id;
        }
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
    }

    pub fn listen_target_label(&self, target_id: Option<&str>) -> String {
        match target_id {
            None => "None".to_string(),
            Some(LISTEN_TARGET_DEFAULT_OUTPUT) => "Default Playback Device".to_string(),
            Some(LISTEN_TARGET_COMMS_OUTPUT) => "Default Communications Device".to_string(),
            Some(id) => self
                .devices
                .iter()
                .find(|d| d.id == id)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "None".to_string()),
        }
    }

    pub fn apply_profile(&mut self, profile_id: &str) -> bool {
        let Some(profile) = self.profiles.iter().find(|p| p.id == profile_id).cloned() else {
            return false;
        };

        let prev_roles = self.roles.clone();
        self.roles = profile.roles;
        if !self.separate_comms_role {
            self.unify_comms_roles();
        }
        self.role_identities = RoleIdentities {
            default_output: self.resolve_identity_for_role(
                DeviceFlow::Output,
                &self.roles.default_output_id,
                &prev_roles.default_output_id,
                self.role_identities.default_output.as_ref(),
            ),
            comms_output: self.resolve_identity_for_role(
                DeviceFlow::Output,
                &self.roles.comms_output_id,
                &prev_roles.comms_output_id,
                self.role_identities.comms_output.as_ref(),
            ),
            default_input: self.resolve_identity_for_role(
                DeviceFlow::Input,
                &self.roles.default_input_id,
                &prev_roles.default_input_id,
                self.role_identities.default_input.as_ref(),
            ),
            comms_input: self.resolve_identity_for_role(
                DeviceFlow::Input,
                &self.roles.comms_input_id,
                &prev_roles.comms_input_id,
                self.role_identities.comms_input.as_ref(),
            ),
        };
        if !self.separate_comms_role {
            self.unify_comms_roles();
        }
        for role_id in [
            self.roles.default_output_id.clone(),
            self.roles.comms_output_id.clone(),
            self.roles.default_input_id.clone(),
            self.roles.comms_input_id.clone(),
        ] {
            if !role_id.is_empty()
                && let Some(device) = self.device_mut(&role_id)
            {
                device.disabled = false;
            }
        }
        for snapshot in profile.device_settings {
            if let Some(device) = self.device_mut(&snapshot.device_id) {
                device.volume = snapshot.volume.min(100);
                device.muted = snapshot.muted;
                let saved_spatial = device.enhancements.previous_spatial_format.clone();
                device.enhancements = snapshot.enhancements;
                if device.enhancements.previous_spatial_format.is_none() {
                    device.enhancements.previous_spatial_format = saved_spatial;
                }
                if device.flow == DeviceFlow::Input {
                    device.listen = Some(snapshot.listen.unwrap_or_default());
                } else {
                    device.listen = None;
                }
            }
        }
        self.active_profile_id = Some(profile.id);
        if self.auto_disable_unused_devices {
            self.sync_auto_disabled_flags();
        }
        true
    }

    pub fn save_current_as_profile(&mut self, name: &str) -> String {
        let trimmed = name.trim();
        let display_name = if trimmed.is_empty() {
            format!("Profile {}", self.profiles.len() + 1)
        } else {
            trimmed.to_string()
        };

        let snapshots = self.capture_snapshots();

        if let Some(existing) = self
            .profiles
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(&display_name))
        {
            existing.name = display_name;
            existing.roles = self.roles.clone();
            existing.device_settings = snapshots;
            let id = existing.id.clone();
            self.active_profile_id = Some(id.clone());
            return id;
        }

        let id = self.unique_profile_id(&display_name);
        self.profiles.push(AudioProfile {
            id: id.clone(),
            name: display_name,
            roles: self.roles.clone(),
            device_settings: snapshots,
        });
        self.active_profile_id = Some(id.clone());
        id
    }

    pub fn delete_profile(&mut self, profile_id: &str) -> bool {
        let before = self.profiles.len();
        self.profiles.retain(|p| p.id != profile_id);
        let removed = self.profiles.len() < before;
        if removed && self.active_profile_id.as_deref() == Some(profile_id) {
            self.active_profile_id = None;
        }
        removed
    }

    pub fn devices_for(&self, flow: DeviceFlow) -> impl Iterator<Item = &AudioDevice> {
        self.devices.iter().filter(move |d| d.flow == flow)
    }

    pub fn filtered_devices(&self, flow: DeviceFlow, query: &str) -> Vec<&AudioDevice> {
        let needle = query.trim().to_ascii_lowercase();
        let mut devices: Vec<&AudioDevice> = self
            .devices_for(flow)
            .filter(|device| {
                needle.is_empty()
                    || device.name.to_ascii_lowercase().contains(&needle)
                    || device.subtitle.to_ascii_lowercase().contains(&needle)
            })
            .collect();
        devices.sort_by_key(|device| !device.pinned);
        devices
    }

    pub fn is_default(&self, device: &AudioDevice) -> bool {
        match device.flow {
            DeviceFlow::Output => self.roles.default_output_id == device.id,
            DeviceFlow::Input => self.roles.default_input_id == device.id,
        }
    }

    pub fn is_comms(&self, device: &AudioDevice) -> bool {
        match device.flow {
            DeviceFlow::Output => self.roles.comms_output_id == device.id,
            DeviceFlow::Input => self.roles.comms_input_id == device.id,
        }
    }

    pub fn active_profile(&self) -> Option<&AudioProfile> {
        let id = self.active_profile_id.as_deref()?;
        self.profiles.iter().find(|p| p.id == id)
    }

    fn unify_comms_roles(&mut self) {
        self.roles.comms_output_id = self.roles.default_output_id.clone();
        self.roles.comms_input_id = self.roles.default_input_id.clone();
        self.role_identities.comms_output = self.role_identities.default_output.clone();
        self.role_identities.comms_input = self.role_identities.default_input.clone();
    }

    fn sync_memory_from_current_state(&mut self) {
        for device in &self.devices {
            sync_remembered_device_entry(&mut self.remembered_devices, device, &self.roles);
        }
        self.sync_role_identities_from_devices();
    }

    fn sync_remembered_device_by_id(&mut self, device_id: &str) {
        if let Some(device) = self.devices.iter().find(|d| d.id == device_id) {
            sync_remembered_device_entry(&mut self.remembered_devices, device, &self.roles);
        }
    }

    fn sync_role_identities_from_devices(&mut self) {
        if let Some(dev) = self
            .devices
            .iter()
            .find(|d| d.id == self.roles.default_output_id && d.flow == DeviceFlow::Output)
        {
            self.role_identities.default_output = Some(DeviceIdentity::from_device(dev));
        }
        if let Some(dev) = self
            .devices
            .iter()
            .find(|d| d.id == self.roles.comms_output_id && d.flow == DeviceFlow::Output)
        {
            self.role_identities.comms_output = Some(DeviceIdentity::from_device(dev));
        }
        if let Some(dev) = self
            .devices
            .iter()
            .find(|d| d.id == self.roles.default_input_id && d.flow == DeviceFlow::Input)
        {
            self.role_identities.default_input = Some(DeviceIdentity::from_device(dev));
        }
        if let Some(dev) = self
            .devices
            .iter()
            .find(|d| d.id == self.roles.comms_input_id && d.flow == DeviceFlow::Input)
        {
            self.role_identities.comms_input = Some(DeviceIdentity::from_device(dev));
        }
    }

    fn resolve_identity_for_role(
        &self,
        flow: DeviceFlow,
        new_id: &str,
        prev_id: &str,
        prev_identity: Option<&DeviceIdentity>,
    ) -> Option<DeviceIdentity> {
        if let Some(dev) = self
            .devices
            .iter()
            .find(|d| d.id == new_id && d.flow == flow)
        {
            return Some(DeviceIdentity::from_device(dev));
        }
        if let Some(mem) = self
            .remembered_devices
            .iter()
            .find(|m| m.id == new_id && m.flow == flow)
        {
            return Some(DeviceIdentity {
                flow: mem.flow,
                name: mem.name.clone(),
                subtitle: mem.subtitle.clone(),
            });
        }
        if new_id == prev_id {
            prev_identity.cloned()
        } else {
            None
        }
    }

    fn reconcile_role_with_identity(
        &self,
        flow: DeviceFlow,
        stored_id: &str,
        stored_identity: Option<&DeviceIdentity>,
        live_id: &str,
        id_remaps: &mut Vec<(String, String)>,
    ) -> (String, Option<DeviceIdentity>) {
        let has_real_devices = self.devices.iter().any(|d| d.id.starts_with('{'));
        let is_legacy_mock =
            !stored_id.is_empty() && !stored_id.starts_with('{') && has_real_devices;

        if self.lock_enabled && !is_legacy_mock {
            // 1. Exact ID match in live devices (matching flow, not disabled).
            if !stored_id.is_empty()
                && let Some(device) = self
                    .devices
                    .iter()
                    .find(|d| d.id == stored_id && d.flow == flow && !d.disabled)
            {
                return (device.id.clone(), Some(DeviceIdentity::from_device(device)));
            }

            // 2. Remapped ID from remembered_devices match.
            if !stored_id.is_empty()
                && let Some((_, new_id)) = id_remaps.iter().find(|(old, _)| old == stored_id)
                && let Some(device) = self
                    .devices
                    .iter()
                    .find(|d| d.id == *new_id && d.flow == flow && !d.disabled)
            {
                return (device.id.clone(), Some(DeviceIdentity::from_device(device)));
            }

            // 3. Identity fallback (exact first, then normalized USB-prefix match).
            if let Some(ident) = stored_identity
                && ident.flow == flow
            {
                let matched = self
                    .devices
                    .iter()
                    .find(|d| !d.disabled && ident.matches_device_exact(d))
                    .or_else(|| {
                        self.devices
                            .iter()
                            .find(|d| !d.disabled && ident.matches_device_normalized(d))
                    });
                if let Some(device) = matched {
                    push_id_remap(id_remaps, stored_id.to_string(), device.id.clone());
                    return (device.id.clone(), Some(DeviceIdentity::from_device(device)));
                }
            }

            // 4. Preserve unplugged real device lock & identity while waiting for replug.
            if stored_id.starts_with('{') {
                let is_present_disabled = self
                    .devices
                    .iter()
                    .any(|d| d.id == stored_id && d.flow == flow && d.disabled);
                if !is_present_disabled {
                    return (stored_id.to_string(), stored_identity.cloned());
                }
            }
        }

        // 5. Fallback to live_role_id (if valid with matching flow) or first enabled device.
        if !live_id.is_empty()
            && let Some(device) = self
                .devices
                .iter()
                .find(|d| d.id == live_id && d.flow == flow)
        {
            return (device.id.clone(), Some(DeviceIdentity::from_device(device)));
        }

        if let Some(device) = self
            .devices_for(flow)
            .find(|d| !d.disabled)
            .or_else(|| self.devices_for(flow).next())
        {
            return (device.id.clone(), Some(DeviceIdentity::from_device(device)));
        }

        (String::new(), None)
    }

    fn device_mut(&mut self, device_id: &str) -> Option<&mut AudioDevice> {
        self.devices.iter_mut().find(|d| d.id == device_id)
    }

    fn capture_snapshots(&self) -> Vec<DeviceSnapshot> {
        self.devices
            .iter()
            .map(|d| DeviceSnapshot {
                device_id: d.id.clone(),
                volume: d.volume,
                muted: d.muted,
                enhancements: d.enhancements.clone(),
                listen: d.listen.clone(),
            })
            .collect()
    }

    fn unique_profile_id(&self, name: &str) -> String {
        let mut base: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        while base.contains("--") {
            base = base.replace("--", "-");
        }
        let base = base.trim_matches('-');
        let base = if base.is_empty() { "profile" } else { base };

        if !self.profiles.iter().any(|p| p.id == base) {
            return base.to_string();
        }
        let mut suffix = 2usize;
        loop {
            let candidate = format!("{base}-{suffix}");
            if !self.profiles.iter().any(|p| p.id == candidate) {
                return candidate;
            }
            suffix += 1;
        }
    }
}

pub fn strip_usb_instance_prefix(s: &str) -> &str {
    let trimmed = s.trim();
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0 && i < bytes.len() && bytes[i] == b'-' {
        let rest = &trimmed[i + 1..];
        let after_ws = rest.trim_start();
        if after_ws.len() < rest.len() && !after_ws.is_empty() {
            return after_ws;
        }
    }
    trimmed
}

fn identities_match_exact(
    flow_a: DeviceFlow,
    name_a: &str,
    subtitle_a: &str,
    flow_b: DeviceFlow,
    name_b: &str,
    subtitle_b: &str,
) -> bool {
    let name_a = name_a.trim();
    let subtitle_a = subtitle_a.trim();
    if name_a.is_empty() && subtitle_a.is_empty() {
        return false;
    }
    flow_a == flow_b
        && name_a.eq_ignore_ascii_case(name_b.trim())
        && subtitle_a.eq_ignore_ascii_case(subtitle_b.trim())
}

fn identities_match_normalized(
    flow_a: DeviceFlow,
    name_a: &str,
    subtitle_a: &str,
    flow_b: DeviceFlow,
    name_b: &str,
    subtitle_b: &str,
) -> bool {
    let norm_name_a = strip_usb_instance_prefix(name_a);
    let norm_subtitle_a = strip_usb_instance_prefix(subtitle_a);
    if norm_name_a.is_empty() && norm_subtitle_a.is_empty() {
        return false;
    }
    flow_a == flow_b
        && norm_name_a.eq_ignore_ascii_case(strip_usb_instance_prefix(name_b))
        && norm_subtitle_a.eq_ignore_ascii_case(strip_usb_instance_prefix(subtitle_b))
}

fn should_remember_device(device: &AudioDevice, roles: &RoleAssignments) -> bool {
    if device.pinned
        || device.previous_enhancements.is_some()
        || device.enhancements.previous_spatial_format.is_some()
        || device
            .listen
            .as_ref()
            .is_some_and(|l| l.enabled || l.target_device_id.is_some())
    {
        return true;
    }
    if device.id.is_empty() {
        return false;
    }
    match device.flow {
        DeviceFlow::Output => {
            device.id == roles.default_output_id || device.id == roles.comms_output_id
        }
        DeviceFlow::Input => {
            device.id == roles.default_input_id || device.id == roles.comms_input_id
        }
    }
}

fn sync_remembered_device_entry(
    remembered: &mut Vec<RememberedDevice>,
    device: &AudioDevice,
    roles: &RoleAssignments,
) {
    if should_remember_device(device, roles) {
        let entry = RememberedDevice::from_device(device);
        if let Some(existing) = remembered.iter_mut().find(|m| m.id == device.id) {
            *existing = entry;
        } else {
            remembered.push(entry);
        }
    } else {
        remembered.retain(|m| m.id != device.id);
    }
}

fn apply_remembered_metadata(
    device: &mut AudioDevice,
    mem: &mut RememberedDevice,
    comms_output_id: &str,
) {
    device.pinned = mem.pinned;
    device.previous_enhancements = mem.previous_enhancements.clone();
    if device.enhancements.previous_spatial_format.is_none() {
        device.enhancements.previous_spatial_format = mem.previous_spatial_format.clone();
    }
    if let (Some(existing_listen), Some(live_listen)) =
        (mem.listen.as_ref(), device.listen.as_mut())
    {
        if live_listen.enabled {
            if existing_listen.target_device_id.as_deref() == Some(LISTEN_TARGET_COMMS_OUTPUT)
                && !comms_output_id.is_empty()
                && live_listen.target_device_id.as_deref() == Some(comms_output_id)
            {
                live_listen.target_device_id = Some(LISTEN_TARGET_COMMS_OUTPUT.to_string());
            }
        } else if matches!(
            existing_listen.target_device_id.as_deref(),
            Some(LISTEN_TARGET_DEFAULT_OUTPUT | LISTEN_TARGET_COMMS_OUTPUT)
        ) {
            live_listen.target_device_id = existing_listen.target_device_id.clone();
        } else if existing_listen.enabled && existing_listen.target_device_id.is_none() {
            live_listen.target_device_id = None;
        }
    }

    mem.id = device.id.clone();
    mem.flow = device.flow;
    mem.name = device.name.clone();
    mem.subtitle = device.subtitle.clone();
    mem.previous_spatial_format = device.enhancements.previous_spatial_format.clone();
    mem.listen = device.listen.clone();
}

fn push_id_remap(id_remaps: &mut Vec<(String, String)>, old_id: String, new_id: String) {
    if old_id.is_empty() || new_id.is_empty() || old_id == new_id {
        return;
    }
    if !id_remaps.iter().any(|(old, _)| old == &old_id) {
        id_remaps.push((old_id, new_id));
    }
}

fn remap_id_in_place(id: &mut String, id_remaps: &[(String, String)]) {
    if let Some((_, new_id)) = id_remaps.iter().find(|(old, _)| old == id) {
        *id = new_id.clone();
    }
}

fn remap_listen_target(listen: &mut Option<ListenConfig>, id_remaps: &[(String, String)]) {
    if let Some(listen_cfg) = listen.as_mut()
        && let Some(target) = listen_cfg.target_device_id.as_mut()
    {
        remap_id_in_place(target, id_remaps);
    }
}

fn dedup_remembered_devices(remembered: &mut Vec<RememberedDevice>) {
    let mut seen_ids: Vec<String> = Vec::with_capacity(remembered.len());
    remembered.retain(|mem| {
        if seen_ids.iter().any(|id| id == &mem.id) {
            false
        } else {
            seen_ids.push(mem.id.clone());
            true
        }
    });
}

fn disable_enhancements_preserving_undo(device: &mut AudioDevice) {
    if device.enhancements.any_enabled() {
        device.previous_enhancements = Some(device.enhancements.clone());
        device.enhancements.disable_all();
    }
}

fn reenable_enhancements_from_undo(device: &mut AudioDevice) {
    if !device.enhancements.any_enabled() {
        let had_spatial_format = device.enhancements.previous_spatial_format.is_some();
        let mut restored = device
            .previous_enhancements
            .take()
            .filter(|prev| prev.any_enabled())
            .unwrap_or(EnhancementsState {
                sys_fx_enabled: true,
                advanced_enabled: true,
                spatial_sound_enabled: false,
                previous_spatial_format: None,
            });
        if had_spatial_format {
            restored.spatial_sound_enabled = true;
        }
        restored.previous_spatial_format = None;
        device.enhancements = restored;
    }
}

fn is_mock_device_id(id: &str) -> bool {
    !id.starts_with('{') && (id.starts_with("out-") || id.starts_with("in-"))
}

fn is_mock_only_profile(profile: &AudioProfile) -> bool {
    let role_ids = [
        profile.roles.default_output_id.as_str(),
        profile.roles.comms_output_id.as_str(),
        profile.roles.default_input_id.as_str(),
        profile.roles.comms_input_id.as_str(),
    ];
    let all_ids: Vec<&str> = role_ids
        .into_iter()
        .chain(profile.device_settings.iter().map(|s| s.device_id.as_str()))
        .filter(|id| !id.is_empty())
        .collect();
    !all_ids.is_empty() && all_ids.into_iter().all(is_mock_device_id)
}
