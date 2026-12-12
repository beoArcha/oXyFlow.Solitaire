//! Command handlers of the bridge session. A handler runs its step on the headless session, then
//! builds the response; `capture` writes the frame after the step and is refused before it when
//! its scale is invalid or when the session is a script, which writes its own frames.

use oxysol_tui::{Headless, Input, UiSnapshot};

use super::BridgeSession;
use super::ProtocolError;
use super::capture::{self, JsonRequest};
use super::describe;
use super::events::diff_events;
use super::export;
use super::input_map::{StartTarget, build_start_config, parse_key_event, parse_mouse_inputs};
use super::protocol::{
    ActionArgs, BridgeEvent, CaptureArgs, ExportArgs, KeyArgs, MouseArgs, ResizeArgs, Response,
    SnapshotArgs, StartArgs, TickArgs,
};

impl BridgeSession {
    pub(super) fn handle_start(&mut self, args: StartArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let include_text = args.include_text;
        let include_state = args.include_state;
        let (config, target) = build_start_config(&args, self.default_seed, self.default_size)?;
        let size = (config.cols, config.rows);
        let mut headless = Headless::new(config)?;
        if let StartTarget::Game(variant) = target {
            headless.start_game(variant, args.seed.or(self.default_seed), true);
        }
        if self.script.is_enabled() {
            let seed = headless
                .snapshot()
                .game_stats
                .map(|stats| stats.seed)
                .or(args.seed)
                .or(self.default_seed);
            self.script.note_start(seed, size);
            self.script.record_warnings(headless.warnings());
        }
        let response = response_of(&headless, Vec::new(), include_text, include_state);
        self.headless = Some(headless);
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_key(&mut self, args: KeyArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let key_event = parse_key_event(&args.key, &args.modifiers)?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        headless.step(Input::Key(key_event))?;
        let response = step_response(
            headless,
            &before,
            Vec::new(),
            args.include_text,
            args.include_state,
        );
        self.script.record_warnings(&response.warnings);
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_mouse(&mut self, args: MouseArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let inputs = parse_mouse_inputs(&args.action, args.x, args.y, &args.modifiers)?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        for input in inputs {
            headless.step(input)?;
        }
        let response = step_response(
            headless,
            &before,
            Vec::new(),
            args.include_text,
            args.include_state,
        );
        self.script.record_warnings(&response.warnings);
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_action(&mut self, args: ActionArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        headless.open_action(&args.id)?;
        let response = step_response(
            headless,
            &before,
            Vec::new(),
            args.include_text,
            args.include_state,
        );
        self.script.record_warnings(&response.warnings);
        self.finish(response, args.capture.as_ref(), None)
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
        let response = step_response(
            headless,
            &before,
            vec![BridgeEvent::Resized {
                cols: args.cols,
                rows: args.rows,
            }],
            args.include_text,
            args.include_state,
        );
        self.script.note_viewport((args.cols, args.rows));
        self.script.record_warnings(&response.warnings);
        self.finish(response, args.capture.as_ref(), None)
    }

    pub(super) fn handle_tick(&mut self, args: TickArgs) -> Result<Response, ProtocolError> {
        self.check_capture(args.capture.as_ref())?;
        let headless = self.headless_mut()?;
        let before = headless.snapshot();
        headless.tick(args.ms)?;
        let response = step_response(
            headless,
            &before,
            Vec::new(),
            args.include_text,
            args.include_state,
        );
        self.script.add_elapsed(args.ms);
        self.script.record_warnings(&response.warnings);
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
            return Ok(self.script.write_frame(headless, plan, response));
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
            Err(err) => {
                response.ok = false;
                response.error = Some(describe(&err));
            }
        }
        Ok(response)
    }

    pub(super) fn handle_quit(&self) -> Response {
        match &self.headless {
            Some(headless) => response_of(headless, vec![BridgeEvent::Quit], false, true),
            None => Response {
                frame_id: None,
                ok: true,
                error: None,
                state: None,
                text_frame: None,
                events: vec![BridgeEvent::Quit],
                images: Vec::new(),
                json: None,
                export: None,
                warnings: Vec::new(),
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
        match capture::write_frame(headless, capture, json) {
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

fn step_response(
    headless: &Headless,
    before: &UiSnapshot,
    mut extra: Vec<BridgeEvent>,
    include_text: bool,
    include_state: bool,
) -> Response {
    let after = headless.snapshot();
    let mut events = diff_events(before, &after);
    events.append(&mut extra);
    if headless.should_quit() {
        events.push(BridgeEvent::Quit);
    }
    Response {
        frame_id: Some(headless.frame_id()),
        ok: true,
        error: None,
        state: include_state.then_some(after),
        text_frame: include_text.then(|| headless.text_frame()),
        events,
        images: Vec::new(),
        json: None,
        export: None,
        warnings: headless.warnings().to_vec(),
    }
}

fn response_of(
    headless: &Headless,
    events: Vec<BridgeEvent>,
    include_text: bool,
    include_state: bool,
) -> Response {
    Response {
        frame_id: Some(headless.frame_id()),
        ok: true,
        error: None,
        state: include_state.then(|| headless.snapshot()),
        text_frame: include_text.then(|| headless.text_frame()),
        events,
        images: Vec::new(),
        json: None,
        export: None,
        warnings: headless.warnings().to_vec(),
    }
}
