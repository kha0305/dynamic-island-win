use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    CurrentSessionChangedEventArgs, GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus, MediaPropertiesChangedEventArgs,
    PlaybackInfoChangedEventArgs, SessionsChangedEventArgs, TimelinePropertiesChangedEventArgs,
};
use windows::Storage::Streams::{DataReader, IInputStream};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::Interface;

use crate::state::{
    MediaDisplayState, MediaSessionSummary, MediaSwitchMode, TimelineState,
    current_windows_filetime_ticks,
};

pub const WM_APP_MEDIA_UPDATE: u32 = WM_APP + 3;

const MAX_THUMBNAIL_BYTES: u64 = 8 * 1024 * 1024;
const TARGET_ARTWORK_PX: u32 = 96;

#[derive(Debug, Clone)]
pub struct DecodedArtwork {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

#[derive(Debug, Clone)]
pub enum ArtworkUpdate {
    Unchanged,
    Clear,
    Set(DecodedArtwork),
}

#[derive(Debug, Clone)]
pub struct MediaUpdate {
    pub display: MediaDisplayState,
    pub artwork: ArtworkUpdate,
}

#[derive(Debug, Clone, Copy)]
pub enum MediaCommand {
    Refresh { check_artwork: bool },
    SessionEvent { id: u64, check_artwork: bool },
    SelectSession(u64),
    SetSwitchMode(MediaSwitchMode),
    TogglePlayPause,
    Next,
    Previous,
    Seek(i64),
    Stop,
}

pub struct MediaWorker {
    cmd_tx: Sender<MediaCommand>,
    update_rx: Receiver<MediaUpdate>,
    handle: Option<JoinHandle<()>>,
}

impl MediaWorker {
    pub fn start(hwnd: HWND, switch_mode: MediaSwitchMode) -> Self {
        let hwnd_raw = hwnd.0 as isize;
        let (cmd_tx, cmd_rx) = mpsc::channel::<MediaCommand>();
        let (update_tx, update_rx) = mpsc::channel::<MediaUpdate>();
        let refresh_tx = cmd_tx.clone();

        let handle = thread::Builder::new()
            .name(String::from("gsmtc-media-worker"))
            .spawn(move || {
                media_worker_loop(hwnd_raw, switch_mode, cmd_rx, refresh_tx, update_tx);
            })
            .ok();

        Self {
            cmd_tx,
            update_rx,
            handle,
        }
    }

    pub fn send_command(&self, cmd: MediaCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn drain_latest_update(&self) -> Option<MediaUpdate> {
        let mut latest: Option<MediaUpdate> = None;
        while let Ok(item) = self.update_rx.try_recv() {
            match (&mut latest, item) {
                (Some(prev), next) => {
                    prev.display = next.display;
                    match next.artwork {
                        ArtworkUpdate::Unchanged => {}
                        other => prev.artwork = other,
                    }
                }
                (None, next) => latest = Some(next),
            }
        }
        latest
    }
}

impl Drop for MediaWorker {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(MediaCommand::Stop);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct WinRtGuard(bool);

impl WinRtGuard {
    fn init() -> Self {
        let ok = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
        Self(ok)
    }
}

impl Drop for WinRtGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { RoUninitialize() };
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SessionSelectionCandidate {
    pub id: u64,
    pub is_playing: bool,
    pub last_played_seq: u64,
}

pub fn choose_active_session_id(
    candidates: &[SessionSelectionCandidate],
    switch_mode: MediaSwitchMode,
    selected_id: Option<u64>,
    windows_current_id: Option<u64>,
) -> Option<u64> {
    if candidates.is_empty() {
        return None;
    }
    if candidates.len() == 1 {
        return Some(candidates[0].id);
    }

    let selected_exists = selected_id.filter(|id| candidates.iter().any(|c| c.id == *id));
    if switch_mode == MediaSwitchMode::Manual && selected_exists.is_some() {
        return selected_exists;
    }

    if let Some(best_playing) = candidates
        .iter()
        .filter(|c| c.is_playing)
        .max_by_key(|c| {
            let is_win_cur = u8::from(windows_current_id == Some(c.id));
            (c.last_played_seq, is_win_cur)
        })
    {
        return Some(best_playing.id);
    }

    if let Some(id) = selected_exists {
        return Some(id);
    }
    if let Some(win_id) = windows_current_id.filter(|id| candidates.iter().any(|c| c.id == *id)) {
        return Some(win_id);
    }
    candidates
        .iter()
        .max_by_key(|c| c.last_played_seq)
        .map(|c| c.id)
}

struct TrackedSession {
    id: u64,
    session: GlobalSystemMediaTransportControlsSession,
    props_token: i64,
    playback_token: i64,
    timeline_token: i64,
    aumid: String,
    source_app: String,
    is_playing: bool,
    title: String,
    artist: String,
    timeline: TimelineState,
    props: Option<windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties>,
    last_played_seq: u64,
}

impl TrackedSession {
    fn new(
        id: u64,
        session: GlobalSystemMediaTransportControlsSession,
        cmd_tx: &Sender<MediaCommand>,
        seq: &mut u64,
    ) -> Self {
        let mut props_token = 0i64;
        let mut playback_token = 0i64;
        let mut timeline_token = 0i64;

        let tx1 = cmd_tx.clone();
        if let Ok(token) = session.MediaPropertiesChanged(&TypedEventHandler::<
            GlobalSystemMediaTransportControlsSession,
            MediaPropertiesChangedEventArgs,
        >::new(move |_, _| {
            let _ = tx1.send(MediaCommand::SessionEvent {
                id,
                check_artwork: true,
            });
            Ok(())
        })) {
            props_token = token;
        }

        let tx2 = cmd_tx.clone();
        if let Ok(token) = session.PlaybackInfoChanged(&TypedEventHandler::<
            GlobalSystemMediaTransportControlsSession,
            PlaybackInfoChangedEventArgs,
        >::new(move |_, _| {
            let _ = tx2.send(MediaCommand::SessionEvent {
                id,
                check_artwork: false,
            });
            Ok(())
        })) {
            playback_token = token;
        }

        let tx3 = cmd_tx.clone();
        if let Ok(token) = session.TimelinePropertiesChanged(&TypedEventHandler::<
            GlobalSystemMediaTransportControlsSession,
            TimelinePropertiesChangedEventArgs,
        >::new(move |_, _| {
            let _ = tx3.send(MediaCommand::SessionEvent {
                id,
                check_artwork: false,
            });
            Ok(())
        })) {
            timeline_token = token;
        }

        let raw_aumid = session
            .SourceAppUserModelId()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        let source_app = friendly_source_name(&raw_aumid);

        let mut item = Self {
            id,
            session,
            props_token,
            playback_token,
            timeline_token,
            aumid: raw_aumid,
            source_app,
            is_playing: false,
            title: String::new(),
            artist: String::new(),
            timeline: TimelineState::default(),
            props: None,
            last_played_seq: 0,
        };
        item.refresh_metadata(true, seq);
        item
    }

    fn detach(&mut self) {
        if self.props_token != 0 {
            let _ = self.session.RemoveMediaPropertiesChanged(self.props_token);
            self.props_token = 0;
        }
        if self.playback_token != 0 {
            let _ = self.session.RemovePlaybackInfoChanged(self.playback_token);
            self.playback_token = 0;
        }
        if self.timeline_token != 0 {
            let _ = self.session.RemoveTimelinePropertiesChanged(self.timeline_token);
            self.timeline_token = 0;
        }
    }

    fn refresh_metadata(&mut self, fetch_props: bool, seq: &mut u64) {
        let was_playing = self.is_playing;
        self.is_playing = self
            .session
            .GetPlaybackInfo()
            .and_then(|info| info.PlaybackStatus())
            .is_ok_and(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
        if self.is_playing && (!was_playing || self.last_played_seq == 0) {
            *seq += 1;
            self.last_played_seq = *seq;
        }
        self.timeline = read_timeline_state(&self.session);

        if fetch_props || self.props.is_none() {
            let props = self
                .session
                .TryGetMediaPropertiesAsync()
                .ok()
                .and_then(|op| op.join().ok());
            let raw_title = props
                .as_ref()
                .and_then(|p| p.Title().ok())
                .map(|s| s.to_string_lossy())
                .unwrap_or_default();
            let raw_artist = props
                .as_ref()
                .and_then(|p| p.Artist().ok())
                .map(|s| s.to_string_lossy())
                .unwrap_or_default();

            self.title = if raw_title.trim().is_empty() {
                if self.source_app.is_empty() {
                    String::from("Đang phát phương tiện")
                } else {
                    self.source_app.clone()
                }
            } else {
                raw_title.trim().to_string()
            };
            self.artist = if raw_artist.trim().is_empty() {
                if self.source_app.is_empty() {
                    String::from("Không rõ nghệ sĩ")
                } else {
                    self.source_app.clone()
                }
            } else {
                raw_artist.trim().to_string()
            };
            self.props = props;
        }
    }
}

impl Drop for TrackedSession {
    fn drop(&mut self) {
        self.detach();
    }
}

struct MultiSessionManager {
    sessions: Vec<TrackedSession>,
    next_id: u64,
    play_seq: u64,
    active_id: Option<u64>,
    switch_mode: MediaSwitchMode,
}

impl MultiSessionManager {
    fn new(switch_mode: MediaSwitchMode) -> Self {
        Self {
            sessions: Vec::new(),
            next_id: 1,
            play_seq: 0,
            active_id: None,
            switch_mode,
        }
    }

    fn sync_from_manager(
        &mut self,
        mgr: &GlobalSystemMediaTransportControlsSessionManager,
        cmd_tx: &Sender<MediaCommand>,
    ) {
        let mut list = Vec::new();
        if let Ok(vec_view) = mgr.GetSessions()
            && let Ok(count) = vec_view.Size()
        {
            for idx in 0..count {
                if let Ok(sess) = vec_view.GetAt(idx) {
                    list.push(sess);
                }
            }
        }
        if list.is_empty()
            && let Ok(cur) = mgr.GetCurrentSession()
        {
            list.push(cur);
        }

        let mut old = std::mem::take(&mut self.sessions);
        let mut next_sessions = Vec::with_capacity(list.len());
        for com_sess in list {
            if let Some(pos) = old.iter().position(|t| t.session == com_sess) {
                let mut reused = old.swap_remove(pos);
                reused.refresh_metadata(false, &mut self.play_seq);
                next_sessions.push(reused);
            } else {
                let id = self.next_id;
                self.next_id += 1;
                next_sessions.push(TrackedSession::new(id, com_sess, cmd_tx, &mut self.play_seq));
            }
        }
        drop(old);
        self.sessions = next_sessions;
    }

    fn refresh_session(&mut self, id: u64, fetch_props: bool) {
        if let Some(item) = self.sessions.iter_mut().find(|s| s.id == id) {
            item.refresh_metadata(fetch_props, &mut self.play_seq);
        }
    }

    fn select_active(&mut self, mgr: &GlobalSystemMediaTransportControlsSessionManager) -> bool {
        let win_cur = mgr.GetCurrentSession().ok().and_then(|cur| {
            self.sessions
                .iter()
                .find(|s| s.session == cur)
                .map(|s| s.id)
        });
        let candidates: Vec<SessionSelectionCandidate> = self
            .sessions
            .iter()
            .map(|s| SessionSelectionCandidate {
                id: s.id,
                is_playing: s.is_playing,
                last_played_seq: s.last_played_seq,
            })
            .collect();
        let next = choose_active_session_id(&candidates, self.switch_mode, self.active_id, win_cur);
        let changed = next != self.active_id;
        self.active_id = next;
        changed
    }

    fn active_session(&self) -> Option<&TrackedSession> {
        let id = self.active_id?;
        self.sessions.iter().find(|s| s.id == id)
    }

    fn detach_all(&mut self) {
        self.sessions.clear();
    }
}

fn media_worker_loop(
    hwnd_raw: isize,
    switch_mode: MediaSwitchMode,
    cmd_rx: Receiver<MediaCommand>,
    cmd_tx: Sender<MediaCommand>,
    update_tx: Sender<MediaUpdate>,
) {
    let _winrt = WinRtGuard::init();
    let wic_factory: Option<IWICImagingFactory> =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok();

    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .ok()
        .and_then(|op| op.join().ok());

    let mut cur_token = 0i64;
    let mut sessions_token = 0i64;
    if let Some(mgr) = &manager {
        let tx = cmd_tx.clone();
        if let Ok(token) = mgr.CurrentSessionChanged(&TypedEventHandler::<
            GlobalSystemMediaTransportControlsSessionManager,
            CurrentSessionChangedEventArgs,
        >::new(move |_, _| {
            let _ = tx.send(MediaCommand::Refresh {
                check_artwork: true,
            });
            Ok(())
        })) {
            cur_token = token;
        }
        let tx2 = cmd_tx.clone();
        if let Ok(token) = mgr.SessionsChanged(&TypedEventHandler::<
            GlobalSystemMediaTransportControlsSessionManager,
            SessionsChangedEventArgs,
        >::new(move |_, _| {
            let _ = tx2.send(MediaCommand::Refresh {
                check_artwork: true,
            });
            Ok(())
        })) {
            sessions_token = token;
        }
    }

    let mut multi = MultiSessionManager::new(switch_mode);
    let mut last_display = MediaDisplayState::default();
    let mut last_artwork_hash: Option<u64> = None;

    if let Some(mgr) = &manager {
        multi.sync_from_manager(mgr, &cmd_tx);
        let _ = multi.select_active(mgr);
        push_snapshot(
            hwnd_raw,
            &multi,
            &update_tx,
            wic_factory.as_ref(),
            &mut last_display,
            &mut last_artwork_hash,
            true,
        );
    }

    struct PendingMediaBatch {
        should_stop: bool,
        need_sync_all: bool,
        check_artwork: bool,
        dirty_sessions: Vec<(u64, bool)>,
        pending_select: Option<u64>,
        pending_mode: Option<MediaSwitchMode>,
        pending_control: Option<MediaCommand>,
    }

    impl PendingMediaBatch {
        fn push(&mut self, cmd: MediaCommand) {
            match cmd {
                MediaCommand::Stop => self.should_stop = true,
                MediaCommand::Refresh { check_artwork: art } => {
                    self.need_sync_all = true;
                    self.check_artwork |= art;
                }
                MediaCommand::SessionEvent {
                    id,
                    check_artwork: art,
                } => {
                    self.check_artwork |= art;
                    if let Some(entry) = self.dirty_sessions.iter_mut().find(|(sid, _)| *sid == id) {
                        entry.1 |= art;
                    } else {
                        self.dirty_sessions.push((id, art));
                    }
                }
                MediaCommand::SelectSession(id) => self.pending_select = Some(id),
                MediaCommand::SetSwitchMode(mode) => self.pending_mode = Some(mode),
                MediaCommand::TogglePlayPause
                | MediaCommand::Next
                | MediaCommand::Previous
                | MediaCommand::Seek(_) => self.pending_control = Some(cmd),
            }
        }
    }

    while let Ok(first_cmd) = cmd_rx.recv() {
        let mut batch = PendingMediaBatch {
            should_stop: false,
            need_sync_all: false,
            check_artwork: false,
            dirty_sessions: Vec::new(),
            pending_select: None,
            pending_mode: None,
            pending_control: None,
        };
        batch.push(first_cmd);
        while !batch.should_stop
            && let Ok(next_cmd) = cmd_rx.try_recv()
        {
            batch.push(next_cmd);
        }

        if batch.should_stop {
            break;
        }

        if let Some(mode) = batch.pending_mode {
            multi.switch_mode = mode;
        }
        if let Some(id) = batch.pending_select
            && multi.sessions.iter().any(|s| s.id == id)
        {
            multi.active_id = Some(id);
            batch.check_artwork = true;
        }

        if let Some(ctrl_cmd) = batch.pending_control
            && let Some(sess) = multi
                .active_session()
                .map(|s| s.session.clone())
                .or_else(|| manager.as_ref().and_then(|m| m.GetCurrentSession().ok()))
        {
            execute_control_command(&sess, ctrl_cmd);
            batch.need_sync_all = true;
        }

        if let Some(mgr) = &manager {
            if batch.need_sync_all {
                multi.sync_from_manager(mgr, &cmd_tx);
            }
            for (sid, fetch_props) in batch.dirty_sessions {
                multi.refresh_session(sid, fetch_props);
            }
            let active_changed = if batch.pending_select.is_some() {
                false
            } else {
                multi.select_active(mgr)
            };
            push_snapshot(
                hwnd_raw,
                &multi,
                &update_tx,
                wic_factory.as_ref(),
                &mut last_display,
                &mut last_artwork_hash,
                batch.check_artwork || active_changed || batch.pending_select.is_some(),
            );
        }
    }

    multi.detach_all();
    if let Some(mgr) = &manager {
        if cur_token != 0 {
            let _ = mgr.RemoveCurrentSessionChanged(cur_token);
        }
        if sessions_token != 0 {
            let _ = mgr.RemoveSessionsChanged(sessions_token);
        }
    }
}

fn execute_control_command(
    session: &GlobalSystemMediaTransportControlsSession,
    cmd: MediaCommand,
) {
    match cmd {
        MediaCommand::TogglePlayPause => {
            if let Ok(op) = session.TryTogglePlayPauseAsync() {
                let _ = op.join();
            }
        }
        MediaCommand::Next => {
            if let Ok(op) = session.TrySkipNextAsync() {
                let _ = op.join();
            }
        }
        MediaCommand::Previous => {
            if let Ok(op) = session.TrySkipPreviousAsync() {
                let _ = op.join();
            }
        }
        MediaCommand::Seek(ticks) => {
            if let Ok(op) = session.TryChangePlaybackPositionAsync(ticks.max(0)) {
                let _ = op.join();
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn push_snapshot(
    hwnd_raw: isize,
    multi: &MultiSessionManager,
    update_tx: &Sender<MediaUpdate>,
    wic: Option<&IWICImagingFactory>,
    last_display: &mut MediaDisplayState,
    last_artwork_hash: &mut Option<u64>,
    force_check_artwork: bool,
) {
    let Some(active) = multi.active_session() else {
        let empty = MediaDisplayState::default();
        if *last_display != empty || last_artwork_hash.is_some() {
            *last_display = empty.clone();
            *last_artwork_hash = None;
            let _ = update_tx.send(MediaUpdate {
                display: empty,
                artwork: ArtworkUpdate::Clear,
            });
            notify_ui(hwnd_raw);
        }
        return;
    };

    let sessions: Vec<MediaSessionSummary> = multi
        .sessions
        .iter()
        .map(|s| MediaSessionSummary {
            id: s.id,
            aumid: s.aumid.clone(),
            source_app: if s.source_app.is_empty() {
                format!("App {}", s.id)
            } else {
                s.source_app.clone()
            },
            title: s.title.clone(),
            is_playing: s.is_playing,
            is_active: s.id == active.id,
        })
        .collect();

    let session_changed = last_display.active_session_id != active.id;
    let track_meta_changed = last_display.title != active.title
        || last_display.artist != active.artist
        || last_display.source_app != active.source_app
        || !last_display.has_session;

    let next_display = MediaDisplayState {
        has_session: true,
        is_playing: active.is_playing,
        title: active.title.clone(),
        artist: active.artist.clone(),
        source_app: active.source_app.clone(),
        active_session_id: active.id,
        timeline: active.timeline,
        sessions,
    };

    let should_check_art =
        session_changed || track_meta_changed || force_check_artwork || last_artwork_hash.is_none();

    let artwork = if should_check_art {
        match (wic, active.props.as_ref()) {
            (Some(factory), Some(media_props)) => {
                fetch_artwork_if_changed(factory, media_props, last_artwork_hash)
            }
            _ => {
                if last_artwork_hash.take().is_some() {
                    ArtworkUpdate::Clear
                } else {
                    ArtworkUpdate::Unchanged
                }
            }
        }
    } else {
        ArtworkUpdate::Unchanged
    };

    let artwork_changed = !matches!(artwork, ArtworkUpdate::Unchanged);
    if *last_display != next_display || artwork_changed {
        *last_display = next_display.clone();
        let _ = update_tx.send(MediaUpdate {
            display: next_display,
            artwork,
        });
        notify_ui(hwnd_raw);
    }
}

fn read_timeline_state(session: &GlobalSystemMediaTransportControlsSession) -> TimelineState {
    let Ok(tl) = session.GetTimelineProperties() else {
        return TimelineState::default();
    };
    let start = tl.StartTime().map(|t| t.Duration).unwrap_or(0);
    let end = tl.EndTime().map(|t| t.Duration).unwrap_or(0);
    let pos = tl.Position().map(|t| t.Duration).unwrap_or(0);
    let updated = tl
        .LastUpdatedTime()
        .map(|d| d.UniversalTime)
        .unwrap_or(0);

    let dur = end - start;
    if dur <= 0 {
        return TimelineState::default();
    }

    let last_updated_filetime_ticks = if updated > 0 {
        updated
    } else {
        current_windows_filetime_ticks()
    };

    TimelineState {
        available: true,
        start_ticks: start,
        end_ticks: end,
        base_position_ticks: pos.clamp(start, end),
        last_updated_filetime_ticks,
    }
}

fn notify_ui(hwnd_raw: isize) {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_APP_MEDIA_UPDATE, WPARAM(0), LPARAM(0));
    }
}

fn fetch_artwork_if_changed(
    wic: &IWICImagingFactory,
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
    last_hash: &mut Option<u64>,
) -> ArtworkUpdate {
    let Some(bytes) = read_thumbnail_bytes(props) else {
        if last_hash.take().is_some() {
            return ArtworkUpdate::Clear;
        }
        return ArtworkUpdate::Unchanged;
    };

    let hash = fnv1a64(&bytes);
    if *last_hash == Some(hash) {
        return ArtworkUpdate::Unchanged;
    }

    match decode_thumbnail_bytes(wic, &bytes) {
        Some(art) => {
            *last_hash = Some(hash);
            ArtworkUpdate::Set(art)
        }
        None => {
            if last_hash.take().is_some() {
                ArtworkUpdate::Clear
            } else {
                ArtworkUpdate::Unchanged
            }
        }
    }
}

fn read_thumbnail_bytes(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Vec<u8>> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > MAX_THUMBNAIL_BYTES {
        return None;
    }

    let size_u32 = size as u32;
    let input_stream: IInputStream = stream.cast().ok()?;
    let reader = DataReader::CreateDataReader(&input_stream).ok()?;
    let loaded = reader.LoadAsync(size_u32).ok()?.join().ok()?;
    if loaded == 0 {
        return None;
    }

    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(bytes)
}

fn decode_thumbnail_bytes(wic: &IWICImagingFactory, bytes: &[u8]) -> Option<DecodedArtwork> {
    let mem_stream = unsafe { wic.CreateStream() }.ok()?;
    unsafe { mem_stream.InitializeFromMemory(bytes) }.ok()?;

    let decoder = unsafe {
        wic.CreateDecoderFromStream(
            &mem_stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnDemand,
        )
    }
    .ok()?;
    let frame = unsafe { decoder.GetFrame(0) }.ok()?;

    let mut src_w = 0u32;
    let mut src_h = 0u32;
    unsafe { frame.GetSize(&mut src_w, &mut src_h) }.ok()?;
    if src_w == 0 || src_h == 0 {
        return None;
    }

    let (dst_w, dst_h) = compute_scaled_dimensions(src_w, src_h, TARGET_ARTWORK_PX);
    let source: IWICBitmapSource = if dst_w != src_w || dst_h != src_h {
        let scaler = unsafe { wic.CreateBitmapScaler() }.ok()?;
        unsafe { scaler.Initialize(&frame, dst_w, dst_h, WICBitmapInterpolationModeFant) }.ok()?;
        scaler.cast().ok()?
    } else {
        frame.cast().ok()?
    };

    let converter = unsafe { wic.CreateFormatConverter() }.ok()?;
    unsafe {
        converter.Initialize(
            &source,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )
    }
    .ok()?;

    let stride = dst_w.checked_mul(4)?;
    let buf_len = (stride as usize).checked_mul(dst_h as usize)?;
    let mut bgra = vec![0u8; buf_len];
    unsafe { converter.CopyPixels(std::ptr::null(), stride, &mut bgra) }.ok()?;

    Some(DecodedArtwork {
        width: dst_w,
        height: dst_h,
        bgra,
    })
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn compute_scaled_dimensions(src_w: u32, src_h: u32, max_dim: u32) -> (u32, u32) {
    if src_w == 0 || src_h == 0 || max_dim == 0 {
        return (1, 1);
    }
    if src_w <= max_dim && src_h <= max_dim {
        return (src_w, src_h);
    }
    if src_w >= src_h {
        let h = ((src_h as u64 * max_dim as u64) / src_w as u64).max(1) as u32;
        (max_dim, h)
    } else {
        let w = ((src_w as u64 * max_dim as u64) / src_h as u64).max(1) as u32;
        (w, max_dim)
    }
}

pub fn friendly_source_name(aumid: &str) -> String {
    let trimmed = aumid.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("spotify") {
        return String::from("Spotify");
    }
    if lower.contains("chrome") {
        return String::from("Google Chrome");
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return String::from("Microsoft Edge");
    }
    if lower.contains("firefox") {
        return String::from("Firefox");
    }
    if lower.contains("vlc") {
        return String::from("VLC Media Player");
    }
    if lower.contains("foobar") {
        return String::from("foobar2000");
    }
    if lower.contains("zune") || lower.contains("mediaplayer") {
        return String::from("Media Player");
    }
    if lower.contains("coccoc") {
        return String::from("Cốc Cốc");
    }

    let tail = trimmed.rsplit('!').next().unwrap_or(trimmed);
    let base = tail.split('_').next().unwrap_or(tail);
    let clean = base
        .strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".EXE"))
        .unwrap_or(base)
        .trim();
    clean.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friendly_names_map_common_players() {
        assert_eq!(
            friendly_source_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
            "Spotify"
        );
        assert_eq!(friendly_source_name("chrome.exe"), "Google Chrome");
        assert_eq!(friendly_source_name("MSEdge"), "Microsoft Edge");
        assert_eq!(friendly_source_name("vlc.exe"), "VLC Media Player");
        assert_eq!(friendly_source_name("CustomApp.exe"), "CustomApp");
        assert_eq!(friendly_source_name(""), "");
    }

    #[test]
    fn scaled_dimensions_respect_max_bound_and_aspect_ratio() {
        assert_eq!(compute_scaled_dimensions(1920, 1080, 96), (96, 54));
        assert_eq!(compute_scaled_dimensions(600, 1200, 96), (48, 96));
        assert_eq!(compute_scaled_dimensions(64, 64, 96), (64, 64));
        assert_eq!(compute_scaled_dimensions(0, 0, 96), (1, 1));
    }

    #[test]
    fn fnv1a_detects_thumbnail_bytes_changes() {
        let h1 = fnv1a64(b"chrome-icon-bytes");
        let h2 = fnv1a64(b"youtube-video-thumb-bytes");
        assert_ne!(h1, h2);
        assert_eq!(h1, fnv1a64(b"chrome-icon-bytes"));
    }

    #[test]
    fn multi_session_selection_supports_autofollow_and_manual() {
        let list = [
            SessionSelectionCandidate {
                id: 1,
                is_playing: false,
                last_played_seq: 10,
            },
            SessionSelectionCandidate {
                id: 2,
                is_playing: true,
                last_played_seq: 12,
            },
            SessionSelectionCandidate {
                id: 3,
                is_playing: true,
                last_played_seq: 18,
            },
        ];
        // AutoFollow picks the newest actively playing session (id=3).
        assert_eq!(
            choose_active_session_id(&list, MediaSwitchMode::AutoFollow, Some(1), Some(2)),
            Some(3)
        );
        // Manual keeps the pinned session (id=1) even while id=2 and id=3 are playing.
        assert_eq!(
            choose_active_session_id(&list, MediaSwitchMode::Manual, Some(1), Some(3)),
            Some(1)
        );
        // If the pinned session closes, Manual falls back to the newest playing session.
        assert_eq!(
            choose_active_session_id(&list, MediaSwitchMode::Manual, Some(99), Some(2)),
            Some(3)
        );
        // With only a single session present, always keep it as in v0.3.5.
        assert_eq!(
            choose_active_session_id(&list[..1], MediaSwitchMode::AutoFollow, None, None),
            Some(1)
        );
        assert_eq!(
            choose_active_session_id(&[], MediaSwitchMode::AutoFollow, Some(1), None),
            None
        );
    }
}
