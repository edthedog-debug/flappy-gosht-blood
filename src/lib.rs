use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent, PointerEvent, Window};

const SCREEN_W: f64 = 400.0;
const SCREEN_H: f64 = 600.0;

const GRAVITY: f64 = 980.0;
const JUMP_FORCE: f64 = -320.0;
const PILLAR_SPEED: f64 = 160.0;
const PILLAR_WIDTH: f64 = 64.0;
const PILLAR_GAP: f64 = 155.0;
const PILLAR_SPAWN_INTERVAL: f64 = 1.65;

const GHOST_X: f64 = 100.0;
const GHOST_RADIUS: f64 = 18.0;

#[derive(Clone, Copy, PartialEq)]
enum GameState {
    Menu,
    Playing,
    GameOver,
}

struct Pillar {
    x: f64,
    gap_y: f64,
    passed: bool,
}

struct Game {
    state: GameState,
    ghost_y: f64,
    ghost_vy: f64,
    ghost_bob: f64,
    pillars: Vec<Pillar>,
    spawn_timer: f64,
    score: u32,
    best_score: u32,
    last_time_ms: f64,
}

impl Game {
    fn new(now_ms: f64) -> Self {
        Self {
            state: GameState::Menu,
            ghost_y: SCREEN_H * 0.45,
            ghost_vy: 0.0,
            ghost_bob: 0.0,
            pillars: Vec::new(),
            spawn_timer: 0.0,
            score: 0,
            best_score: 0,
            last_time_ms: now_ms,
        }
    }

    fn reset(&mut self) {
        self.state = GameState::Playing;
        self.ghost_y = SCREEN_H * 0.45;
        self.ghost_vy = JUMP_FORCE * 0.7;
        self.pillars.clear();
        self.spawn_timer = 0.0;
        self.score = 0;
    }

    fn flap(&mut self) {
        match self.state {
            GameState::Menu | GameState::GameOver => self.reset(),
            GameState::Playing => self.ghost_vy = JUMP_FORCE,
        }
    }

    fn spawn_pillar(&mut self) {
        let min_y = 120.0;
        let max_y = SCREEN_H - 120.0 - PILLAR_GAP;
        let gap_y = min_y + js_sys::Math::random() * (max_y - min_y);

        self.pillars.push(Pillar {
            x: SCREEN_W + 20.0,
            gap_y,
            passed: false,
        });
    }

    fn trigger_game_over(&mut self) {
        self.state = GameState::GameOver;
        if self.score > self.best_score {
            self.best_score = self.score;
        }
    }

    fn update(&mut self, dt: f64) {
        match self.state {
            GameState::Menu => {
                self.ghost_bob += dt * 4.0;
                self.ghost_y = (SCREEN_H * 0.45) + self.ghost_bob.sin() * 14.0;
            }
            GameState::Playing => {
                self.ghost_vy += GRAVITY * dt;
                self.ghost_y += self.ghost_vy * dt;

                if self.ghost_y - GHOST_RADIUS < 0.0 || self.ghost_y + GHOST_RADIUS > SCREEN_H {
                    self.trigger_game_over();
                    return;
                }

                self.spawn_timer += dt;
                if self.spawn_timer >= PILLAR_SPAWN_INTERVAL {
                    self.spawn_timer = 0.0;
                    self.spawn_pillar();
                }

                let mut hit = false;
                for pillar in &mut self.pillars {
                    pillar.x -= PILLAR_SPEED * dt;

                    if !pillar.passed && pillar.x + PILLAR_WIDTH < GHOST_X {
                        pillar.passed = true;
                        self.score += 1;
                    }

                    let hit_x = (GHOST_X + GHOST_RADIUS * 0.8) > pillar.x
                        && (GHOST_X - GHOST_RADIUS * 0.8) < (pillar.x + PILLAR_WIDTH);
                    let hit_top = (self.ghost_y - GHOST_RADIUS * 0.8) < pillar.gap_y;
                    let hit_bottom =
                        (self.ghost_y + GHOST_RADIUS * 0.8) > (pillar.gap_y + PILLAR_GAP);

                    if hit_x && (hit_top || hit_bottom) {
                        hit = true;
                    }
                }

                if hit {
                    self.trigger_game_over();
                    return;
                }

                self.pillars.retain(|p| p.x + PILLAR_WIDTH > -20.0);
            }
            GameState::GameOver => {}
        }
    }

    fn render(&self, ctx: &CanvasRenderingContext2d) {
        // Background
        ctx.set_fill_style_str("#0b0f19");
        ctx.fill_rect(0.0, 0.0, SCREEN_W, SCREEN_H);

        // Moon
        ctx.set_fill_style_str("#e2e8f022");
        ctx.begin_path();
        let _ = ctx.arc(310.0, 110.0, 48.0, 0.0, PI * 2.0);
        ctx.fill();

        ctx.set_fill_style_str("#f1f5f944");
        ctx.begin_path();
        let _ = ctx.arc(310.0, 110.0, 34.0, 0.0, PI * 2.0);
        ctx.fill();

        // Pillars
        for pillar in &self.pillars {
            ctx.set_fill_style_str("#1e293b");
            ctx.set_stroke_style_str("#475569");
            ctx.set_line_width(2.0);

            ctx.fill_rect(pillar.x, 0.0, PILLAR_WIDTH, pillar.gap_y);
            ctx.stroke_rect(pillar.x, 0.0, PILLAR_WIDTH, pillar.gap_y);

            let bottom_y = pillar.gap_y + PILLAR_GAP;
            let bottom_h = SCREEN_H - bottom_y;
            ctx.fill_rect(pillar.x, bottom_y, PILLAR_WIDTH, bottom_h);
            ctx.stroke_rect(pillar.x, bottom_y, PILLAR_WIDTH, bottom_h);

            ctx.set_fill_style_str("#6366f1");
            ctx.fill_rect(pillar.x - 4.0, pillar.gap_y - 12.0, PILLAR_WIDTH + 8.0, 12.0);
            ctx.fill_rect(pillar.x - 4.0, bottom_y, PILLAR_WIDTH + 8.0, 12.0);
        }

        // Ghost
        let angle = (self.ghost_vy * 0.001).clamp(-0.35, 0.45);
        ctx.save();
        let _ = ctx.translate(GHOST_X, self.ghost_y);
        let _ = ctx.rotate(angle);

        ctx.set_fill_style_str("#a78bfa33");
        ctx.begin_path();
        let _ = ctx.arc(0.0, 0.0, GHOST_RADIUS + 8.0, 0.0, PI * 2.0);
        ctx.fill();

        ctx.set_fill_style_str("#f8fafc");
        ctx.begin_path();
        let _ = ctx.arc(0.0, -4.0, GHOST_RADIUS, PI, 0.0);
        ctx.line_to(GHOST_RADIUS, GHOST_RADIUS);
        ctx.line_to(GHOST_RADIUS * 0.5, GHOST_RADIUS * 0.65);
        ctx.line_to(0.0, GHOST_RADIUS);
        ctx.line_to(-GHOST_RADIUS * 0.5, GHOST_RADIUS * 0.65);
        ctx.line_to(-GHOST_RADIUS, GHOST_RADIUS);
        ctx.close_path();
        ctx.fill();

        ctx.set_fill_style_str("#0f172a");
        ctx.begin_path();
        let _ = ctx.arc(6.0, -5.0, 3.2, 0.0, PI * 2.0);
        let _ = ctx.arc(-4.0, -5.0, 3.2, 0.0, PI * 2.0);
        ctx.fill();

        ctx.set_fill_style_str("#c084fc88");
        ctx.begin_path();
        let _ = ctx.arc(10.0, 1.0, 2.5, 0.0, PI * 2.0);
        let _ = ctx.arc(-8.0, 1.0, 2.5, 0.0, PI * 2.0);
        ctx.fill();

        ctx.restore();

        // Score
        ctx.set_text_align("center");
        ctx.set_fill_style_str("#f8fafc");
        ctx.set_font("bold 36px system-ui, sans-serif");
        let _ = ctx.fill_text(&self.score.to_string(), SCREEN_W * 0.5, 65.0);

        // Overlays
        match self.state {
            GameState::Menu => {
                ctx.set_font("bold 28px system-ui, sans-serif");
                ctx.set_fill_style_str("#c084fc");
                let _ = ctx.fill_text("FLAPPY GHOST", SCREEN_W * 0.5, 190.0);

                ctx.set_font("16px system-ui, sans-serif");
                ctx.set_fill_style_str("#cbd5e1");
                let _ = ctx.fill_text("Tap or press Space to float", SCREEN_W * 0.5, 340.0);
            }
            GameState::GameOver => {
                ctx.set_fill_style_str("#0f172acc");
                ctx.fill_rect(60.0, 210.0, SCREEN_W - 120.0, 160.0);
                ctx.set_stroke_style_str("#6366f1");
                ctx.stroke_rect(60.0, 210.0, SCREEN_W - 120.0, 160.0);

                ctx.set_font("bold 26px system-ui, sans-serif");
                ctx.set_fill_style_str("#f87171");
                let _ = ctx.fill_text("GAME OVER", SCREEN_W * 0.5, 255.0);

                ctx.set_font("18px system-ui, sans-serif");
                ctx.set_fill_style_str("#f8fafc");
                let score_text = format!("Score: {}  |  Best: {}", self.score, self.best_score);
                let _ = ctx.fill_text(&score_text, SCREEN_W * 0.5, 295.0);

                ctx.set_font("14px system-ui, sans-serif");
                ctx.set_fill_style_str("#94a3b8");
                let _ = ctx.fill_text("Tap or press Space to retry", SCREEN_W * 0.5, 340.0);
            }
            GameState::Playing => {}
        }
    }
}

fn window() -> Window {
    web_sys::window().expect("no global window exists")
}

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    window()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register requestAnimationFrame");
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let win = window();
    let doc = win.document().expect("should have a document");
    let canvas = doc
        .get_element_by_id("game-canvas")
        .expect("canvas element not found")
        .dyn_into::<HtmlCanvasElement>()?;

    let dpr = win.device_pixel_ratio().min(2.0);
    canvas.set_width((SCREEN_W * dpr) as u32);
    canvas.set_height((SCREEN_H * dpr) as u32);

    let ctx = canvas
        .get_context("2d")?
        .expect("2d context unavailable")
        .dyn_into::<CanvasRenderingContext2d>()?;
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

    let now = win.performance().map(|p| p.now()).unwrap_or(0.0);
    let game = Rc::new(RefCell::new(Game::new(now)));

    // Pointer / Touch controls (iOS friendly)
    {
        let game = Rc::clone(&game);
        let closure = Closure::<dyn FnMut(_)>::new(move |e: PointerEvent| {
            e.prevent_default();
            game.borrow_mut().flap();
        });
        canvas.add_event_listener_with_callback("pointerdown", closure.as_ref().unchecked_ref())?;
        closure.forget();
    }

    // Keyboard controls
    {
        let game = Rc::clone(&game);
        let closure = Closure::<dyn FnMut(_)>::new(move |e: KeyboardEvent| {
            let code = e.code();
            if code == "Space" || code == "ArrowUp" {
                e.prevent_default();
                game.borrow_mut().flap();
            }
        });
        win.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())?;
        closure.forget();
    }

    // Game loop
    let f = Rc::new(RefCell::new(None));
    let g = Rc::clone(&f);

    *g.borrow_mut() = Some(Closure::new(move || {
        let now_ms = window().performance().map(|p| p.now()).unwrap_or(0.0);
        {
            let mut game = game.borrow_mut();
            let dt = ((now_ms - game.last_time_ms) / 1000.0).clamp(0.0, 0.05);
            game.last_time_ms = now_ms;
            game.update(dt);
            game.render(&ctx);
        }
        request_animation_frame(f.borrow().as_ref().unwrap());
    }));

    request_animation_frame(g.borrow().as_ref().unwrap());
    Ok(())
}