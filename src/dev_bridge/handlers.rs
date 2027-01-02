//! Command handlers of the bridge session. A handler runs its step on the headless session, then
//! builds the response; `capture` writes the frame after the step and is refused before it when
//! its scale is invalid or when the session is a script, which writes its own frames.

use oxysol_snapshot::{Rgb, StripLayout, StripTile, compose_strip};
use oxysol_tui::{DEFAULT_STRIP_FRAMES, Headless, Input, LayoutWarning, STRIP_COUNTS, UiSnapshot};

use super::BridgeSession;
use super::ProtocolError;
use super::capture::{self, JsonRequest};
use super::describe;
use super::events::diff_events;
use super::export;
use super::input_map::{StartTarget, build_start_config, parse_key_event, parse_win};
use super::mouse::{MouseArgs, held_after, mouse_inputs, pointer_after};
use super::offered::offered;
#[cfg(debug_assertions)]
use super::protocol::SyntheticTraceArgs;
use super::protocol::{
    ActionArgs, BridgeEvent, CaptureArgs, ExportArgs, KeyArgs, PlayArgs, ResizeArgs, Response,
    SnapshotArgs, StartArgs, TickArgs, WinArgs, WinStripArgs,
};
use super::state::BridgeState;

impl BridgeSession {
    pub(super) fn handle_start(&mut self, args: StartArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let include_text = args.include_text;
        let include_state = args.include_state;
        let (config, target) = build_start_config(&args, self.default_seed, self.default_size)?;
        let size = (config.cols, config.rows);
        let start_seed = args.seed.or(self.default_seed);
        let mut headless = Headless::new(config)?;
        if let StartTarget::Game(variant) = target {
            headless.start_game(variant, start_seed, args.undo);
        }
        if self.script.is_enabled() {
            let seed = headless
                .snapshot()
                .game_stats
                .map(|stats| stats.seed)
                .or(start_seed);
            self.script.note_start(seed, size);
            self.script.record_warnings(headless.warnings());
        }
        let response = response_of(&headless, Vec::new(), include_text, include_state);
        self.headless = Some(headless);
        self.held = None;
        self.last_pointer = None;
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_key(&mut self, args: KeyArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let key_event = parse_key_event(&args.key, &args.modifiers)?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        headless.step(Input::Key(key_event))?;
        let warnings = headless.warnings().to_vec();
        let response = self.stepped(
            before,
            Vec::new(),
            warnings,
            args.include_text,
            args.include_state,
        )?;
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_mouse(&mut self, args: MouseArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let held = self.held;
        let last_pointer = self.last_pointer;
        let headless = self.headless_mut()?;
        let area = headless.buffer().area;
        let size = (area.width, area.height);
        let inputs = mouse_inputs(&args, held, size, &|| headless.targets())?;
        let held = held_after(&inputs, held);
        let pointer = pointer_after(&inputs, last_pointer);
        let before = headless.snapshot();
        let mut warnings = Vec::new();
        headless.step_all(inputs, &mut warnings)?;
        self.held = held;
        self.last_pointer = pointer;
        let response = self.stepped(
            before,
            Vec::new(),
            warnings,
            args.include_text,
            args.include_state,
        )?;
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_action(&mut self, args: ActionArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        let mut warnings = Vec::new();
        let outcome = headless.open_action(&args.id, &mut warnings);
        let response = self.stepped(
            before,
            Vec::new(),
            warnings,
            args.include_text,
            args.include_state,
        )?;
        match outcome {
            Ok(()) => self.finish(response, args.capture.as_ref(), None),
            Err(error) => Ok(failed(response, &error)),
        }
    }

    pub(super) fn handle_play(&mut self, args: PlayArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        let outcome = headless.play(&args.code);
        let warnings = if outcome.is_ok() {
            headless.warnings().to_vec()
        } else {
            Vec::new()
        };
        let response = self.stepped(
            before,
            Vec::new(),
            warnings,
            args.include_text,
            args.include_state,
        )?;
        match outcome {
            Ok(()) => self.finish(response, args.capture.as_ref(), None),
            Err(error) => Ok(failed(response, &error)),
        }
    }

    pub(super) fn handle_win(&mut self, args: WinArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let id = parse_win(&args.id)?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        let outcome = headless.show_win(id);
        let warnings = if outcome.is_ok() {
            headless.warnings().to_vec()
        } else {
            Vec::new()
        };
        let response = self.stepped(
            before,
            Vec::new(),
            warnings,
            args.include_text,
            args.include_state,
        )?;
        match outcome {
            Ok(()) => self.finish(response, args.capture.as_ref(), None),
            Err(error) => Ok(failed(response, &error)),
        }
    }

    pub(super) fn handle_win_strip(
        &mut self,
        args: WinStripArgs,
    ) -> Result<Response, ProtocolError> {
        let id = parse_win(&args.id)?;
        let requested = args.frames.unwrap_or(DEFAULT_STRIP_FRAMES);
        if !STRIP_COUNTS.contains(&requested) {
            let valid = STRIP_COUNTS
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(ProtocolError::InvalidStripFrames {
                count: requested,
                valid,
            });
        }
        capture::validate_scale(args.scale)?;
        if !self.script.is_enabled() {
            if args.name.is_some() {
                return Err(ProtocolError::NameOutsideScript);
            }
            if args.svg_path.is_none() && args.png_path.is_none() {
                return Err(ProtocolError::NoStripOutput);
            }
        }
        let headless = self.headless.as_ref().ok_or(ProtocolError::NotStarted)?;
        let rendered = headless.render_win_strip(id, requested);
        let (fg, bg) = headless.theme().default_rgb();
        let buffer = build_strip_buffer(rendered, fg, bg);
        if self.script.is_enabled() {
            let fallback = format!("strip-{}-{requested}", id.id());
            return self
                .script
                .write_strip_frame(headless, &buffer, &args, &fallback);
        }
        let images = capture::write_buffer(
            &buffer,
            (fg, bg),
            args.svg_path.as_deref(),
            args.png_path.as_deref(),
            args.scale,
        )?;
        Ok(Response {
            images,
            ..Response::ok(Some(headless.frame_id()))
        })
    }

    pub(super) fn handle_resize(&mut self, args: ResizeArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        if args.cols == 0 || args.rows == 0 {
            return Err(ProtocolError::InvalidDimensions {
                cols: args.cols,
                rows: args.rows,
            });
        }
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        headless.resize(args.cols, args.rows)?;
        let warnings = headless.warnings().to_vec();
        let response = self.stepped(
            before,
            vec![BridgeEvent::Resized {
                cols: args.cols,
                rows: args.rows,
            }],
            warnings,
            args.include_text,
            args.include_state,
        )?;
        self.script.note_viewport((args.cols, args.rows));
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_tick(&mut self, args: TickArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        headless.tick(args.ms)?;
        let warnings = headless.warnings().to_vec();
        let response = self.stepped(
            before,
            Vec::new(),
            warnings,
            args.include_text,
            args.include_state,
        )?;
        self.script.add_elapsed(args.ms);
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_snapshot(
        &mut self,
        args: SnapshotArgs,
    ) -> Result<Response, ProtocolError> {
        if self.script.is_enabled() {
            let headless = self.headless.as_ref().ok_or(ProtocolError::NotStarted)?;
            let plan = self.script.plan_frame(&args)?;
            let response = response_of(headless, Vec::new(), args.include_text, args.include_state);
            return Ok(self
                .script
                .write_frame(headless, plan, self.last_pointer, response));
        }
        if args.name.is_some() {
            return Err(ProtocolError::NameOutsideScript);
        }
        let capture = args.capture();
        capture::validate(Some(&capture))?;
        let json = args.json_path.as_ref().map(|path| JsonRequest {
            path: path.clone(),
            view: args.view.unwrap_or(export::DEFAULT_VIEW_BESIDE_PICTURE),
        });
        let headless = self.headless.as_ref().ok_or(ProtocolError::NotStarted)?;
        let response = response_of(headless, Vec::new(), args.include_text, args.include_state);
        self.finish(response, Some(&capture), json.as_ref())
    }

    pub(super) fn handle_export(&mut self, args: ExportArgs) -> Result<Response, ProtocolError> {
        if self.script.is_enabled() {
            return Err(ProtocolError::ExportInScript);
        }
        let headless = self.headless.as_ref().ok_or(ProtocolError::NotStarted)?;
        let mut response = response_of(headless, Vec::new(), false, true);
        match export::command_text(headless, args.view, args.format) {
            Ok(text) => response.export = Some(text),
            Err(err) => response = failed(response, &err),
        }
        Ok(response)
    }

    #[cfg(debug_assertions)]
    pub(super) fn handle_synthetic_trace(
        &mut self,
        args: SyntheticTraceArgs,
    ) -> Result<Response, ProtocolError> {
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        let warnings = headless.record_synthetic_hover_frames(args.frames.unwrap_or(1));
        self.stepped(before, Vec::new(), warnings, false, false)
    }

    pub(super) fn handle_describe(&self) -> Result<Response, ProtocolError> {
        if self.script.is_enabled() {
            return Err(ProtocolError::DescribeInScript);
        }
        Ok(Response {
            offered: Some(offered()?),
            ..Response::ok(self.frame_id())
        })
    }

    pub(super) fn handle_quit(&self) -> Response {
        match &self.headless {
            Some(headless) => response_of(headless, vec![BridgeEvent::Quit], false, true),
            None => Response {
                events: vec![BridgeEvent::Quit],
                ..Response::ok(None)
            },
        }
    }

    pub(super) fn headless_mut(&mut self) -> Result<&mut Headless, ProtocolError> {
        self.headless.as_mut().ok_or(ProtocolError::NotStarted)
    }

    /// Refuses `capture` in a script, then checks its scale as for any session.
    fn check_capture(&self, capture: Option<&CaptureArgs>) -> Result<(), ProtocolError> {
        if self.script.is_enabled() && capture.is_some() {
            return Err(ProtocolError::ScriptOutputField("capture"));
        }
        capture::validate(capture)
    }

    /// The response of a command that stepped the session one or more times: the last frame, the
    /// events of the whole run and the layout warnings of every frame it drew, recorded for the
    /// script, so that an `action` or a `mouse` checks as much as the key presses it replaces.
    fn stepped(
        &mut self,
        before: UiSnapshot,
        extra: Vec<BridgeEvent>,
        warnings: Vec<LayoutWarning>,
        include_text: bool,
        include_state: bool,
    ) -> Result<Response, ProtocolError> {
        let response = {
            let headless = self.headless.as_ref().ok_or(ProtocolError::NotStarted)?;
            step_response(
                headless,
                &before,
                extra,
                include_text,
                include_state,
                warnings,
            )
        };
        self.script.record_warnings(&response.warnings);
        Ok(response)
    }

    /// Writes the frame named by `capture` and the export `json` asks for. A failed write
    /// keeps the step's response (its `frame_id`, `events` and requested
    /// `state`/`text_frame`) and marks it `ok: false`.
    fn finish(
        &self,
        mut response: Response,
        capture: Option<&CaptureArgs>,
        json: Option<&JsonRequest>,
    ) -> Result<Response, ProtocolError> {
        let headless = self.headless.as_ref().ok_or(ProtocolError::NotStarted)?;
        match capture::write_frame(headless, capture, json, self.last_pointer) {
            Ok(written) => {
                response.images = written.images;
                response.json = written.json;
            }
            Err(err) => {
                response.ok = false;
                response.error = Some(describe(&err));
            }
        }
        Ok(response)
    }
}

/// The response of a command that ran before failing: it keeps its frame, state, events and
/// warnings, so a refusal that happened after a few presses still reports what it drew.
fn failed(mut response: Response, error: &dyn std::error::Error) -> Response {
    response.ok = false;
    response.error = Some(describe(error));
    response
}

fn step_response(
    headless: &Headless,
    before: &UiSnapshot,
    mut extra: Vec<BridgeEvent>,
    include_text: bool,
    include_state: bool,
    warnings: Vec<LayoutWarning>,
) -> Response {
    let after = headless.snapshot();
    let mut events = diff_events(before, &after);
    events.append(&mut extra);
    if headless.should_quit() {
        events.push(BridgeEvent::Quit);
    }
    Response {
        state: include_state.then(|| BridgeState::of(headless)),
        text_frame: include_text.then(|| headless.text_frame()),
        events,
        warnings,
        ..Response::ok(Some(headless.frame_id()))
    }
}

fn response_of(
    headless: &Headless,
    events: Vec<BridgeEvent>,
    include_text: bool,
    include_state: bool,
) -> Response {
    Response {
        state: include_state.then(|| BridgeState::of(headless)),
        text_frame: include_text.then(|| headless.text_frame()),
        events,
        warnings: headless.warnings().to_vec(),
        ..Response::ok(Some(headless.frame_id()))
    }
}

const STRIP_GAP_COLS: u16 = 2;
const STRIP_GAP_ROWS: u16 = 1;
const STRIP_PAD_COLS: u16 = 2;
const STRIP_PAD_ROWS: u16 = 1;

fn build_strip_buffer(
    rendered: Vec<oxysol_tui::RenderedStripFrame>,
    fg: [u8; 3],
    bg: [u8; 3],
) -> oxysol_snapshot::Buffer {
    let columns = match rendered.len() {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 4,
    };
    let tiles: Vec<StripTile> = rendered
        .into_iter()
        .map(|item| StripTile {
            buffer: item.buffer,
            label: item.label,
        })
        .collect();
    compose_strip(
        &tiles,
        StripLayout {
            columns,
            gap_cols: STRIP_GAP_COLS,
            gap_rows: STRIP_GAP_ROWS,
            pad_cols: STRIP_PAD_COLS,
            pad_rows: STRIP_PAD_ROWS,
            fg: Rgb::from(fg),
            bg: Rgb::from(bg),
        },
    )
}
