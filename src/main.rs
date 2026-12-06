mod math;
mod progress;

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use math::{solution_plan, Difficulty, Equation, Operation, EXERCISES, EXERCISE_COUNT};
use progress::Progress;

const VIEW_WIDTH: f32 = 1280.0;
const VIEW_HEIGHT: f32 = 720.0;
const ROOM_COUNT: usize = 6;
const STATIONS_PER_ROOM: usize = 3;
const PLAYER_SPEED: f32 = 250.0;
const INTERACTION_DISTANCE: f32 = 92.0;

const BACKGROUND: Color = Color::new(0.055, 0.075, 0.13, 1.0);
const PANEL: Color = Color::new(0.98, 0.985, 1.0, 1.0);
const INK: Color = Color::new(0.10, 0.14, 0.24, 1.0);
const MUTED: Color = Color::new(0.43, 0.48, 0.58, 1.0);
const PRIMARY: Color = Color::new(0.30, 0.45, 0.92, 1.0);
const PRIMARY_DARK: Color = Color::new(0.18, 0.28, 0.63, 1.0);
const TEAL: Color = Color::new(0.12, 0.72, 0.68, 1.0);
const GOLD: Color = Color::new(1.0, 0.72, 0.22, 1.0);
const SUCCESS: Color = Color::new(0.16, 0.67, 0.39, 1.0);
const ERROR: Color = Color::new(0.84, 0.24, 0.29, 1.0);
const BORDER: Color = Color::new(0.81, 0.84, 0.91, 1.0);
const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);

const ROOM_NAMES: [&str; ROOM_COUNT] = [
    "Atrio dei circuiti",
    "Galleria dei cristalli",
    "Officina dei meccanismi",
    "Tunnel delle correnti",
    "Torre dei segnali",
    "Nucleo del laboratorio",
];

const STATION_LAYOUTS: [[(f32, f32); STATIONS_PER_ROOM]; ROOM_COUNT] = [
    [(300.0, 250.0), (610.0, 510.0), (930.0, 250.0)],
    [(280.0, 500.0), (610.0, 245.0), (940.0, 500.0)],
    [(285.0, 265.0), (590.0, 505.0), (920.0, 285.0)],
    [(290.0, 510.0), (615.0, 255.0), (940.0, 490.0)],
    [(300.0, 255.0), (590.0, 495.0), (920.0, 255.0)],
    [(280.0, 490.0), (605.0, 250.0), (930.0, 490.0)],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Intro,
    World,
    Puzzle,
    Victory,
}

#[derive(Clone, Debug)]
struct Step {
    before: Equation,
    operation: Operation,
    after: Equation,
}

#[derive(Clone, Debug)]
struct Station {
    exercise_index: usize,
    equation: Equation,
    steps: Vec<Step>,
    solved: bool,
    hints_used: u32,
}

#[derive(Clone, Debug)]
struct Player {
    position: Vec2,
    facing: Vec2,
    moving: bool,
}

#[derive(Clone, Debug)]
struct Particle {
    position: Vec2,
    velocity: Vec2,
    color: Color,
    life: f32,
    max_life: f32,
}

#[derive(Clone, Copy)]
enum SoundEffect {
    Click,
    Card,
    Hint,
    Error,
    Success,
    Portal,
}

struct Sounds {
    click: Option<Sound>,
    card: Option<Sound>,
    hint: Option<Sound>,
    error: Option<Sound>,
    success: Option<Sound>,
    portal: Option<Sound>,
    enabled: bool,
}

impl Sounds {
    async fn load() -> Self {
        Self {
            click: load_optional_sound("click", include_bytes!("../assets/audio/click.wav")).await,
            card: load_optional_sound("card", include_bytes!("../assets/audio/card.wav")).await,
            hint: load_optional_sound("hint", include_bytes!("../assets/audio/hint.wav")).await,
            error: load_optional_sound("error", include_bytes!("../assets/audio/error.wav")).await,
            success: load_optional_sound("success", include_bytes!("../assets/audio/success.wav"))
                .await,
            portal: load_optional_sound("portal", include_bytes!("../assets/audio/portal.wav"))
                .await,
            enabled: true,
        }
    }

    fn play(&self, effect: SoundEffect) {
        if !self.enabled {
            return;
        }

        let (sound, volume) = match effect {
            SoundEffect::Click => (&self.click, 0.30),
            SoundEffect::Card => (&self.card, 0.45),
            SoundEffect::Hint => (&self.hint, 0.45),
            SoundEffect::Error => (&self.error, 0.35),
            SoundEffect::Success => (&self.success, 0.55),
            SoundEffect::Portal => (&self.portal, 0.50),
        };
        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }

    fn status(&self) -> &'static str {
        if self.enabled {
            "M - Suoni: ON"
        } else {
            "M - Suoni: OFF"
        }
    }
}

async fn load_optional_sound(name: &str, data: &[u8]) -> Option<Sound> {
    match load_sound_from_bytes(data).await {
        Ok(sound) => Some(sound),
        Err(error) => {
            eprintln!("Impossibile decodificare il suono '{name}': {error}");
            None
        }
    }
}

struct App {
    screen: Screen,
    room: usize,
    stations: Vec<Station>,
    player: Player,
    puzzle_station: Option<usize>,
    hint_visible: bool,
    puzzle_feedback: Option<String>,
    world_message: Option<String>,
    message_time: f32,
    particles: Vec<Particle>,
    progress: Progress,
    sounds: Sounds,
    save_notice: Option<String>,
    reset_progress_armed: bool,
    tutorial_visible: bool,
}

impl App {
    fn new(sounds: Sounds) -> Self {
        let progress = Progress::load();
        let room = first_open_room(&progress).unwrap_or(ROOM_COUNT - 1);
        let mut app = Self {
            screen: Screen::Intro,
            room,
            stations: Vec::new(),
            player: Player {
                position: Vec2::new(105.0, 390.0),
                facing: Vec2::new(1.0, 0.0),
                moving: false,
            },
            puzzle_station: None,
            hint_visible: false,
            puzzle_feedback: None,
            world_message: None,
            message_time: 0.0,
            particles: Vec::new(),
            progress,
            sounds,
            save_notice: None,
            reset_progress_armed: false,
            tutorial_visible: true,
        };
        app.load_room(room);
        app
    }

    fn load_room(&mut self, room: usize) {
        self.room = room;
        self.stations = (0..STATIONS_PER_ROOM)
            .map(|slot| {
                let exercise_index = room * STATIONS_PER_ROOM + slot;
                let exercise = EXERCISES[exercise_index];
                let solved = self.progress.is_completed(exercise_index);
                Station {
                    exercise_index,
                    equation: if solved {
                        Equation::new(1, 0, 0, exercise.expected_solution)
                    } else {
                        exercise.equation
                    },
                    steps: Vec::new(),
                    solved,
                    hints_used: 0,
                }
            })
            .collect();
        self.player.position = Vec2::new(105.0, 390.0);
        self.player.facing = Vec2::new(1.0, 0.0);
        self.player.moving = false;
        self.puzzle_station = None;
        self.hint_visible = false;
        self.puzzle_feedback = None;
        self.particles.clear();
        self.save_notice = None;

        if self.room_complete() {
            self.show_world_message("Il portale e' attivo: raggiungilo e premi E.", 5.0);
        } else {
            self.show_world_message("Cerca un modulo spento, avvicinati e premi E.", 5.0);
        }
    }

    fn start_adventure(&mut self) {
        self.sounds.play(SoundEffect::Click);
        if self.progress.completed_count() == EXERCISE_COUNT {
            self.screen = Screen::Victory;
        } else {
            let room = first_open_room(&self.progress).unwrap_or(self.room);
            self.load_room(room);
            self.screen = Screen::World;
        }
    }

    fn room_complete(&self) -> bool {
        self.stations.iter().all(|station| station.solved)
    }

    fn solved_in_room(&self) -> usize {
        self.stations
            .iter()
            .filter(|station| station.solved)
            .count()
    }

    fn show_world_message(&mut self, text: &str, seconds: f32) {
        self.world_message = Some(text.to_string());
        self.message_time = seconds;
    }

    fn nearest_station(&self) -> Option<usize> {
        self.stations
            .iter()
            .enumerate()
            .filter_map(|(index, _)| {
                let position = station_position(self.room, index);
                let distance = self.player.position.distance(position);
                (distance <= INTERACTION_DISTANCE).then_some((index, distance))
            })
            .min_by(|(_, first), (_, second)| first.total_cmp(second))
            .map(|(index, _)| index)
    }

    fn near_exit(&self) -> bool {
        self.player.position.distance(exit_position()) <= INTERACTION_DISTANCE + 15.0
    }

    fn open_puzzle(&mut self, station_index: usize) {
        if self.stations[station_index].solved {
            self.sounds.play(SoundEffect::Error);
            self.show_world_message(
                "Questo modulo e' gia' attivo. Cerca la prossima luce spenta.",
                3.0,
            );
            return;
        }
        self.puzzle_station = Some(station_index);
        self.hint_visible = self.progress.completed_count() == 0;
        self.puzzle_feedback = self
            .hint_visible
            .then(|| "Primo enigma guidato: Bit illumina la carta consigliata.".to_string());
        self.sounds.play(if self.hint_visible {
            SoundEffect::Hint
        } else {
            SoundEffect::Click
        });
        self.screen = Screen::Puzzle;
        self.tutorial_visible = false;
    }

    fn close_puzzle(&mut self) {
        self.sounds.play(SoundEffect::Click);
        self.screen = Screen::World;
        self.puzzle_station = None;
        self.hint_visible = false;
        self.puzzle_feedback = None;
        if self.room_complete() {
            self.show_world_message(
                "Stanza riattivata! Raggiungi il portale a destra e premi E.",
                5.0,
            );
        } else {
            self.show_world_message("Ottimo! Cerca il prossimo modulo spento.", 3.5);
        }
    }

    fn apply_station_operation(&mut self, station_index: usize, operation: Operation) {
        let mut completed = false;
        let mut operation_applied = false;
        self.puzzle_feedback = {
            let station = &mut self.stations[station_index];
            match station.equation.apply(operation) {
                Ok(transformed) => {
                    operation_applied = true;
                    station.steps.push(Step {
                        before: station.equation,
                        operation,
                        after: transformed,
                    });
                    station.equation = transformed;
                    self.hint_visible = false;
                    if let Some(solution) = station.equation.solution() {
                        debug_assert_eq!(
                            solution,
                            EXERCISES[station.exercise_index].expected_solution
                        );
                        station.solved = true;
                        completed = true;
                    }
                    Some(format!("{operation}: la bilancia resta in equilibrio."))
                }
                Err(error) => Some(error.message().to_string()),
            }
        };
        if !completed && self.progress.completed_count() == 0 {
            self.hint_visible = true;
        }

        if completed {
            let exercise_index = self.stations[station_index].exercise_index;
            self.progress.mark_completed(exercise_index);
            self.save_notice = match self.progress.save() {
                Ok(()) => None,
                Err(error) => Some(format!("Progresso non salvato: {error}")),
            };
            self.spawn_celebration(station_position(self.room, station_index));
            self.sounds.play(SoundEffect::Success);
        } else if operation_applied {
            self.sounds.play(SoundEffect::Card);
        } else {
            self.sounds.play(SoundEffect::Error);
        }
    }

    fn undo_station_step(&mut self, station_index: usize) {
        let station = &mut self.stations[station_index];
        if let Some(step) = station.steps.pop() {
            station.equation = step.before;
            self.hint_visible = false;
            self.puzzle_feedback = Some("Ultimo passaggio annullato.".to_string());
            self.sounds.play(SoundEffect::Click);
        }
    }

    fn reset_station(&mut self, station_index: usize) {
        self.sounds.play(SoundEffect::Click);
        let station = &mut self.stations[station_index];
        station.equation = EXERCISES[station.exercise_index].equation;
        station.steps.clear();
        self.hint_visible = false;
        self.puzzle_feedback = Some("Modulo ripristinato. Prova un altro percorso.".to_string());
    }

    fn request_hint(&mut self, station_index: usize) {
        if !self.hint_visible {
            self.stations[station_index].hints_used += 1;
        }
        self.hint_visible = true;
        self.puzzle_feedback = Some("Bit ha illuminato una carta consigliata.".to_string());
        self.sounds.play(SoundEffect::Hint);
    }

    fn next_room(&mut self) {
        if !self.room_complete() {
            self.sounds.play(SoundEffect::Error);
            self.show_world_message(
                "Il portale e' spento: riattiva prima tutti e tre i moduli.",
                3.5,
            );
            return;
        }

        self.sounds.play(SoundEffect::Portal);
        if self.room + 1 < ROOM_COUNT {
            let next_room = self.room + 1;
            self.load_room(next_room);
            self.screen = Screen::World;
        } else {
            self.screen = Screen::Victory;
            self.puzzle_station = None;
        }
    }

    fn reset_progress(&mut self) {
        self.sounds.play(SoundEffect::Click);
        self.progress.reset();
        self.reset_progress_armed = false;
        self.tutorial_visible = true;
        self.load_room(0);
        self.save_notice = match self.progress.save() {
            Ok(()) => Some("Nuova partita pronta.".to_string()),
            Err(error) => Some(format!("Salvataggio non riuscito: {error}")),
        };
        self.screen = Screen::Intro;
    }

    fn spawn_celebration(&mut self, position: Vec2) {
        for index in 0..30 {
            let angle = index as f32 * 2.399;
            let speed = 65.0 + (index % 6) as f32 * 18.0;
            let life = 0.9 + (index % 4) as f32 * 0.18;
            self.particles.push(Particle {
                position,
                velocity: Vec2::new(angle.cos() * speed, angle.sin() * speed - 45.0),
                color: match index % 3 {
                    0 => GOLD,
                    1 => TEAL,
                    _ => PRIMARY,
                },
                life,
                max_life: life,
            });
        }
    }

    fn update(&mut self) {
        let dt = get_frame_time().min(0.05);

        if is_key_pressed(KeyCode::M) && self.sounds.toggle() {
            self.sounds.play(SoundEffect::Click);
        }

        if is_key_pressed(KeyCode::Escape) {
            match self.screen {
                Screen::Puzzle => self.close_puzzle(),
                Screen::World | Screen::Victory => {
                    self.sounds.play(SoundEffect::Click);
                    self.screen = Screen::Intro;
                }
                Screen::Intro => {}
            }
        }

        if self.screen == Screen::Intro
            && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
        {
            self.start_adventure();
        }

        if self.screen == Screen::World {
            self.update_player(dt);
            self.update_particles(dt);
            self.update_world_interaction();
        } else if self.screen == Screen::Puzzle && is_key_pressed(KeyCode::H) {
            if let Some(index) = self.puzzle_station {
                if !self.stations[index].solved {
                    self.request_hint(index);
                }
            }
        }

        if self.message_time > 0.0 {
            self.message_time -= dt;
            if self.message_time <= 0.0 {
                self.world_message = None;
            }
        }
    }

    fn update_player(&mut self, dt: f32) {
        let mut direction = Vec2::ZERO;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            direction.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            direction.x += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            direction.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            direction.y += 1.0;
        }

        self.player.moving = direction.length_squared() > 0.0;
        if self.player.moving {
            direction = direction.normalize();
            self.player.facing = direction;
            self.player.position += direction * PLAYER_SPEED * dt;
            self.tutorial_visible = false;
        }

        self.player.position.x = self.player.position.x.clamp(58.0, 1210.0);
        self.player.position.y = self.player.position.y.clamp(135.0, 625.0);
    }

    fn update_world_interaction(&mut self) {
        if !is_key_pressed(KeyCode::E) && !is_key_pressed(KeyCode::Space) {
            return;
        }

        if let Some(index) = self.nearest_station() {
            self.open_puzzle(index);
        } else if self.near_exit() {
            self.next_room();
        } else {
            self.sounds.play(SoundEffect::Error);
            self.show_world_message(
                "Avvicinati a un modulo o al portale prima di interagire.",
                2.5,
            );
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for particle in &mut self.particles {
            particle.position += particle.velocity * dt;
            particle.velocity.y += 90.0 * dt;
            particle.life -= dt;
        }
        self.particles.retain(|particle| particle.life > 0.0);
    }
}

fn first_open_room(progress: &Progress) -> Option<usize> {
    (0..ROOM_COUNT).find(|room| {
        (0..STATIONS_PER_ROOM).any(|slot| !progress.is_completed(room * STATIONS_PER_ROOM + slot))
    })
}

fn station_position(room: usize, station: usize) -> Vec2 {
    let (x, y) = STATION_LAYOUTS[room][station];
    Vec2::new(x, y)
}

fn exit_position() -> Vec2 {
    Vec2::new(1165.0, 390.0)
}

fn recommended_operation(equation: Equation) -> Option<Operation> {
    solution_plan(equation).and_then(|plan| plan.first().copied())
}

fn operation_choices(equation: Equation, salt: usize) -> Vec<Operation> {
    let Some(recommended) = recommended_operation(equation) else {
        return Vec::new();
    };
    let candidates = [
        Operation::AddConstant(1),
        Operation::AddConstant(-1),
        Operation::AddX(1),
        Operation::AddX(-1),
        Operation::Divide(2),
        Operation::ChangeSigns,
        Operation::AddConstant(2),
        Operation::AddConstant(-2),
        Operation::Divide(3),
    ];

    let mut alternatives = Vec::new();
    for offset in 0..candidates.len() {
        let operation = candidates[(salt / 3 + offset) % candidates.len()];
        if operation != recommended
            && equation.apply(operation).is_ok()
            && !alternatives.contains(&operation)
        {
            alternatives.push(operation);
        }
    }

    let mut choices = vec![recommended];
    choices.extend(alternatives.into_iter().take(2));
    let rotation = salt % choices.len();
    choices.rotate_right(rotation);
    choices
}

fn operation_card_text(operation: Operation) -> (String, &'static str) {
    match operation {
        Operation::AddConstant(value) if value >= 0 => {
            (format!("Aggiungi {value}"), "a entrambi i membri")
        }
        Operation::AddConstant(value) => (format!("Togli {}", value.abs()), "da entrambi i membri"),
        Operation::AddX(1) => ("Aggiungi x".to_string(), "a entrambi i membri"),
        Operation::AddX(-1) => ("Togli x".to_string(), "da entrambi i membri"),
        Operation::AddX(value) if value >= 0 => {
            (format!("Aggiungi {value}x"), "a entrambi i membri")
        }
        Operation::AddX(value) => (format!("Togli {}x", value.abs()), "da entrambi i membri"),
        Operation::Divide(divisor) => (
            format!("Dividi per {divisor}"),
            "ogni termine di entrambi i membri",
        ),
        Operation::ChangeSigns => (
            "Cambia i segni".to_string(),
            "moltiplica ogni termine per -1",
        ),
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Nova e il Laboratorio delle Equazioni".to_string(),
        window_width: VIEW_WIDTH as i32,
        window_height: VIEW_HEIGHT as i32,
        window_resizable: true,
        ..Default::default()
    }
}

fn game_camera() -> Camera2D {
    Camera2D {
        target: vec2(VIEW_WIDTH / 2.0, VIEW_HEIGHT / 2.0),
        // Sul render target principale uno zoom Y positivo mantiene l'origine in alto.
        zoom: vec2(2.0 / VIEW_WIDTH, 2.0 / VIEW_HEIGHT),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let sounds = Sounds::load().await;
    let mut app = App::new(sounds);

    loop {
        clear_background(BACKGROUND);
        let camera = game_camera();
        set_camera(&camera);
        let mouse = camera.screen_to_world(mouse_position().into());

        app.update();
        match app.screen {
            Screen::Intro => draw_intro(&mut app, mouse),
            Screen::World => draw_world(&app),
            Screen::Puzzle => {
                draw_world(&app);
                draw_puzzle(&mut app, mouse);
            }
            Screen::Victory => draw_victory(&mut app, mouse),
        }

        next_frame().await;
    }
}

fn draw_intro(app: &mut App, mouse: Vec2) {
    draw_intro_background();
    text_centered("NOVA", 640.0, 90.0, 54, WHITE);
    text_centered("E IL LABORATORIO DELLE EQUAZIONI", 640.0, 133.0, 28, TEAL);
    text_centered(
        "Un'avventura di esplorazione e enigmi algebrici",
        640.0,
        170.0,
        19,
        Color::new(0.74, 0.79, 0.91, 1.0),
    );

    draw_panel(Rect::new(170.0, 202.0, 940.0, 350.0));
    draw_text("IL LABORATORIO E' SPENTO.", 210.0, 246.0, 25.0, INK);
    draw_text(
        "Aiuta Nova a riattivare 18 moduli e a raggiungere il nucleo.",
        210.0,
        276.0,
        20.0,
        MUTED,
    );
    draw_text(
        "Negli enigmi, trova x applicando ogni operazione a entrambi i membri.",
        210.0,
        306.0,
        17.0,
        PRIMARY_DARK,
    );

    let instructions = [
        ("1", "ESPLORA", "Muovi Nova con WASD o con le frecce."),
        (
            "2",
            "INTERAGISCI",
            "Avvicinati a una luce e premi E o Spazio.",
        ),
        ("3", "TROVA X", "Isola x fino a ottenere x = numero."),
    ];
    for (index, (number, title, description)) in instructions.into_iter().enumerate() {
        let x = 215.0 + index as f32 * 305.0;
        draw_circle(x + 24.0, 348.0, 23.0, PRIMARY);
        text_centered(number, x + 24.0, 356.0, 22, WHITE);
        draw_text(title, x, 405.0, 19.0, PRIMARY_DARK);
        draw_wrapped_text(description, x, 438.0, 260.0, 18, 24.0, INK);
    }

    let completed = app.progress.completed_count();
    let start_label = if completed == EXERCISE_COUNT {
        "Rivivi il finale"
    } else if completed == 0 {
        "Inizia la missione"
    } else {
        "Continua la missione"
    };
    if draw_button(
        Rect::new(430.0, 476.0, 420.0, 54.0),
        start_label,
        mouse,
        ButtonStyle::Primary,
        true,
    ) {
        app.start_adventure();
    }

    text_centered(
        &format!("Progresso: {completed}/18 moduli  |  6 stanze  |  Nessun cronometro"),
        640.0,
        588.0,
        18,
        WHITE,
    );
    text_centered(
        "Durante gli enigmi: H chiede aiuto a Bit, Esc torna all'esplorazione.",
        640.0,
        619.0,
        16,
        Color::new(0.68, 0.74, 0.87, 1.0),
    );
    text_centered(
        app.sounds.status(),
        640.0,
        647.0,
        15,
        Color::new(0.68, 0.74, 0.87, 1.0),
    );

    if draw_button(
        Rect::new(1030.0, 650.0, 200.0, 40.0),
        if app.reset_progress_armed {
            "Conferma azzeramento"
        } else {
            "Nuova partita"
        },
        mouse,
        ButtonStyle::Dark,
        true,
    ) {
        if app.reset_progress_armed {
            app.reset_progress();
        } else {
            app.sounds.play(SoundEffect::Click);
            app.reset_progress_armed = true;
        }
    }
    if let Some(notice) = &app.save_notice {
        draw_text(notice, 45.0, 679.0, 16.0, GOLD);
    }
}

fn draw_intro_background() {
    for index in 0..18 {
        let x = 35.0 + (index * 83) as f32 % 1210.0;
        let y = 35.0 + (index * 137) as f32 % 620.0;
        let pulse = 0.35 + ((get_time() as f32 * 1.8 + index as f32).sin() + 1.0) * 0.2;
        draw_circle(
            x,
            y,
            3.0 + index as f32 % 3.0,
            Color::new(0.25, 0.75, 0.76, pulse),
        );
    }
    draw_circle(1130.0, 120.0, 170.0, Color::new(0.20, 0.34, 0.68, 0.16));
    draw_circle(100.0, 630.0, 210.0, Color::new(0.10, 0.65, 0.59, 0.09));
}

fn draw_world(app: &App) {
    let room_color = room_accent(app.room);
    draw_rectangle(
        0.0,
        0.0,
        VIEW_WIDTH,
        88.0,
        Color::new(0.045, 0.06, 0.11, 1.0),
    );
    draw_text(
        format!(
            "STANZA {}/6  -  {}",
            app.room + 1,
            ROOM_NAMES[app.room].to_uppercase()
        ),
        35.0,
        39.0,
        24.0,
        WHITE,
    );
    draw_text(
        format!(
            "Difficolta': {}",
            EXERCISES[app.room * 3].difficulty.label()
        ),
        37.0,
        67.0,
        16.0,
        Color::new(0.66, 0.72, 0.86, 1.0),
    );
    draw_text(
        format!("Moduli attivi: {}/3", app.solved_in_room()),
        970.0,
        39.0,
        21.0,
        WHITE,
    );
    for (index, station) in app.stations.iter().enumerate() {
        draw_circle(
            1000.0 + index as f32 * 35.0,
            62.0,
            7.0,
            if station.solved {
                TEAL
            } else {
                Color::new(0.28, 0.32, 0.42, 1.0)
            },
        );
    }

    draw_rectangle(
        24.0,
        100.0,
        1232.0,
        554.0,
        Color::new(0.11, 0.145, 0.22, 1.0),
    );
    draw_rectangle(
        38.0,
        114.0,
        1204.0,
        526.0,
        Color::new(0.15, 0.19, 0.28, 1.0),
    );
    for x in (58..1230).step_by(64) {
        draw_line(
            x as f32,
            114.0,
            x as f32,
            640.0,
            1.0,
            Color::new(0.28, 0.34, 0.45, 0.23),
        );
    }
    for y in (130..640).step_by(64) {
        draw_line(
            38.0,
            y as f32,
            1242.0,
            y as f32,
            1.0,
            Color::new(0.28, 0.34, 0.45, 0.23),
        );
    }
    draw_rectangle(38.0, 114.0, 1204.0, 10.0, room_color);
    draw_rectangle(38.0, 630.0, 1204.0, 10.0, Color::new(0.09, 0.12, 0.19, 1.0));

    draw_room_decorations(app.room, room_color);
    draw_exit(app.room_complete(), room_color);

    for index in 0..STATIONS_PER_ROOM {
        draw_station(
            station_position(app.room, index),
            index,
            app.stations[index].solved,
            room_color,
        );
    }

    for particle in &app.particles {
        let alpha = (particle.life / particle.max_life).clamp(0.0, 1.0);
        draw_circle(
            particle.position.x,
            particle.position.y,
            4.0,
            Color::new(particle.color.r, particle.color.g, particle.color.b, alpha),
        );
    }

    draw_player(&app.player);
    draw_bit(app.player.position);

    if app.tutorial_visible {
        draw_panel(Rect::new(345.0, 112.0, 590.0, 58.0));
        text_centered(
            "Muovi Nova con WASD o le frecce. Vicino a un modulo, premi E.",
            640.0,
            148.0,
            18,
            INK,
        );
    } else if let Some(message) = &app.world_message {
        draw_rectangle(
            350.0,
            108.0,
            580.0,
            48.0,
            Color::new(0.04, 0.06, 0.12, 0.92),
        );
        text_centered(message, 640.0, 139.0, 17, WHITE);
    }

    if let Some(index) = app.nearest_station() {
        let position = station_position(app.room, index);
        draw_interaction_prompt(
            position + Vec2::new(0.0, -82.0),
            if app.stations[index].solved {
                "E - Modulo attivo"
            } else {
                "E - Ripara il modulo"
            },
        );
    } else if app.near_exit() {
        draw_interaction_prompt(
            exit_position() + Vec2::new(-20.0, -112.0),
            if app.room_complete() {
                "E - Attraversa il portale"
            } else {
                "Servono 3 moduli attivi"
            },
        );
    }

    draw_rectangle(
        0.0,
        662.0,
        VIEW_WIDTH,
        58.0,
        Color::new(0.045, 0.06, 0.11, 1.0),
    );
    draw_text("WASD / FRECCE  Muovi", 35.0, 698.0, 17.0, WHITE);
    draw_text("E / SPAZIO  Interagisci", 340.0, 698.0, 17.0, WHITE);
    draw_text("H  Aiuto", 640.0, 698.0, 17.0, WHITE);
    draw_text(app.sounds.status(), 790.0, 698.0, 16.0, WHITE);
    draw_text("ESC  Menu", 1080.0, 698.0, 17.0, WHITE);
}

fn room_accent(room: usize) -> Color {
    match room {
        0 => TEAL,
        1 => Color::new(0.55, 0.43, 0.90, 1.0),
        2 => Color::new(0.96, 0.58, 0.24, 1.0),
        3 => Color::new(0.25, 0.65, 0.94, 1.0),
        4 => Color::new(0.92, 0.38, 0.55, 1.0),
        _ => GOLD,
    }
}

fn draw_room_decorations(room: usize, accent: Color) {
    for index in 0..5 {
        let x = 130.0 + index as f32 * 245.0 + (room % 2) as f32 * 25.0;
        draw_rectangle(x, 135.0, 90.0, 16.0, Color::new(0.08, 0.11, 0.18, 1.0));
        draw_circle(x + 15.0, 143.0, 4.0, accent);
        draw_circle(x + 31.0, 143.0, 4.0, Color::new(0.30, 0.36, 0.47, 1.0));
    }
    draw_line(
        65.0,
        590.0,
        260.0,
        590.0,
        8.0,
        Color::new(0.09, 0.12, 0.19, 1.0),
    );
    draw_line(
        1010.0,
        190.0,
        1200.0,
        190.0,
        8.0,
        Color::new(0.09, 0.12, 0.19, 1.0),
    );
}

fn draw_station(position: Vec2, index: usize, solved: bool, accent: Color) {
    let time = get_time() as f32;
    let pulse = if solved {
        0.0
    } else {
        (time * 3.0 + index as f32).sin() * 5.0
    };
    let glow = if solved { SUCCESS } else { accent };
    draw_circle(
        position.x,
        position.y + 12.0,
        52.0,
        Color::new(0.02, 0.03, 0.06, 0.35),
    );
    draw_circle(
        position.x,
        position.y,
        53.0 + pulse,
        Color::new(glow.r, glow.g, glow.b, 0.12),
    );
    draw_circle(
        position.x,
        position.y,
        44.0,
        Color::new(0.07, 0.10, 0.16, 1.0),
    );
    draw_circle(position.x, position.y, 35.0, glow);
    draw_circle(
        position.x,
        position.y,
        27.0,
        Color::new(0.12, 0.16, 0.24, 1.0),
    );

    if solved {
        draw_line(
            position.x - 13.0,
            position.y,
            position.x - 3.0,
            position.y + 11.0,
            5.0,
            WHITE,
        );
        draw_line(
            position.x - 3.0,
            position.y + 11.0,
            position.x + 16.0,
            position.y - 13.0,
            5.0,
            WHITE,
        );
    } else {
        text_centered(
            &format!("{}", index + 1),
            position.x,
            position.y + 9.0,
            26,
            WHITE,
        );
    }
    text_centered(
        if solved {
            "MODULO ATTIVO"
        } else {
            "MODULO SPENTO"
        },
        position.x,
        position.y + 76.0,
        14,
        if solved { SUCCESS } else { WHITE },
    );
}

fn draw_exit(open: bool, accent: Color) {
    let position = exit_position();
    let color = if open {
        TEAL
    } else {
        Color::new(0.29, 0.33, 0.43, 1.0)
    };
    if open {
        let pulse = ((get_time() as f32 * 3.0).sin() + 1.0) * 7.0;
        draw_rectangle(
            position.x - 48.0 - pulse / 2.0,
            position.y - 92.0 - pulse / 2.0,
            96.0 + pulse,
            184.0 + pulse,
            Color::new(accent.r, accent.g, accent.b, 0.10),
        );
    }
    draw_rectangle(position.x - 43.0, position.y - 86.0, 86.0, 172.0, color);
    draw_rectangle(
        position.x - 31.0,
        position.y - 72.0,
        62.0,
        144.0,
        BACKGROUND,
    );
    if open {
        for index in 0..5 {
            let offset = ((get_time() as f32 * 35.0 + index as f32 * 29.0) % 130.0) - 65.0;
            draw_line(
                position.x - 22.0,
                position.y + offset,
                position.x + 22.0,
                position.y + offset,
                3.0,
                TEAL,
            );
        }
    } else {
        draw_circle(position.x + 19.0, position.y, 5.0, GOLD);
    }
    text_centered(
        if open {
            "PORTALE ATTIVO"
        } else {
            "PORTALE SPENTO"
        },
        position.x,
        position.y + 112.0,
        14,
        if open { TEAL } else { MUTED },
    );
}

fn draw_player(player: &Player) {
    let bounce = if player.moving {
        (get_time() as f32 * 13.0).sin() * 2.5
    } else {
        0.0
    };
    let position = player.position + Vec2::new(0.0, bounce);
    draw_circle(
        position.x,
        position.y + 20.0,
        22.0,
        Color::new(0.02, 0.03, 0.06, 0.40),
    );
    draw_rectangle(position.x - 17.0, position.y - 2.0, 34.0, 38.0, PRIMARY);
    draw_circle(
        position.x,
        position.y - 11.0,
        23.0,
        Color::new(0.93, 0.72, 0.55, 1.0),
    );
    draw_circle(
        position.x,
        position.y - 20.0,
        22.0,
        Color::new(0.20, 0.12, 0.18, 1.0),
    );
    draw_rectangle(
        position.x - 23.0,
        position.y - 20.0,
        46.0,
        10.0,
        Color::new(0.20, 0.12, 0.18, 1.0),
    );

    let eye_offset = player.facing * 3.0;
    draw_circle(
        position.x - 8.0 + eye_offset.x,
        position.y - 9.0 + eye_offset.y,
        3.0,
        INK,
    );
    draw_circle(
        position.x + 8.0 + eye_offset.x,
        position.y - 9.0 + eye_offset.y,
        3.0,
        INK,
    );
    draw_line(
        position.x - 13.0,
        position.y + 35.0,
        position.x - 15.0,
        position.y + 45.0,
        7.0,
        INK,
    );
    draw_line(
        position.x + 13.0,
        position.y + 35.0,
        position.x + 15.0,
        position.y + 45.0,
        7.0,
        INK,
    );
}

fn draw_bit(player_position: Vec2) {
    let position =
        player_position + Vec2::new(-43.0, -42.0 + (get_time() as f32 * 3.0).sin() * 4.0);
    draw_line(
        position.x,
        position.y - 15.0,
        position.x,
        position.y - 24.0,
        2.0,
        TEAL,
    );
    draw_circle(position.x, position.y - 26.0, 4.0, GOLD);
    draw_circle(position.x, position.y, 17.0, TEAL);
    draw_circle(position.x - 6.0, position.y - 2.0, 3.0, INK);
    draw_circle(position.x + 6.0, position.y - 2.0, 3.0, INK);
    text_centered("BIT", position.x, position.y - 36.0, 11, WHITE);
}

fn draw_interaction_prompt(position: Vec2, text: &str) {
    let width = measure_text(text, None, 17, 1.0).width + 30.0;
    draw_rectangle(
        position.x - width / 2.0,
        position.y - 25.0,
        width,
        36.0,
        GOLD,
    );
    text_centered(text, position.x, position.y, 17, INK);
}

fn draw_puzzle(app: &mut App, mouse: Vec2) {
    draw_rectangle(
        0.0,
        0.0,
        VIEW_WIDTH,
        VIEW_HEIGHT,
        Color::new(0.02, 0.03, 0.07, 0.78),
    );
    draw_panel(Rect::new(90.0, 20.0, 1100.0, 680.0));

    let Some(station_index) = app.puzzle_station else {
        app.screen = Screen::World;
        return;
    };
    let solved = app.stations[station_index].solved;
    let equation = app.stations[station_index].equation;

    draw_text(
        format!("MODULO {}  -  RIPARA IL CIRCUITO", station_index + 1),
        125.0,
        58.0,
        21.0,
        PRIMARY_DARK,
    );
    if !solved
        && draw_button(
            Rect::new(1015.0, 38.0, 140.0, 40.0),
            "Torna fuori",
            mouse,
            ButtonStyle::Ghost,
            true,
        )
    {
        app.close_puzzle();
        return;
    }

    text_centered(app.sounds.status(), 640.0, 674.0, 15, MUTED);

    if solved {
        draw_puzzle_success(app, station_index, mouse);
        return;
    }

    text_centered(
        "OBIETTIVO: trova il valore di x. Isola x fino ad arrivare a x = numero (o numero = x).",
        640.0,
        93.0,
        18,
        PRIMARY_DARK,
    );
    text_centered(
        "1. Applica ogni operazione a ENTRAMBI i membri: non modificare mai un solo lato.",
        640.0,
        120.0,
        16,
        MUTED,
    );
    text_centered(
        "2. Aggiungi o sottrai lo stesso numero o termine in x su entrambi i membri.",
        640.0,
        142.0,
        16,
        MUTED,
    );
    text_centered(
        "3. Dividi TUTTI i termini per lo stesso numero diverso da zero; qui la divisione deve essere esatta.",
        640.0,
        164.0,
        16,
        MUTED,
    );
    text_centered(
        "4. 'Cambia i segni' moltiplica per -1 ogni termine di entrambi i membri.",
        640.0,
        186.0,
        16,
        MUTED,
    );
    text_centered(&equation.to_string(), 640.0, 231.0, 38, INK);
    draw_puzzle_balance(equation);

    if app.hint_visible {
        if let Some(recommended) = recommended_operation(equation) {
            let (title, _) = operation_card_text(recommended);
            text_centered(
                &format!("Bit: prova '{title}'."),
                640.0,
                349.0,
                18,
                PRIMARY_DARK,
            );
        }
    } else {
        text_centered(
            "Scegli una carta: cerca di eliminare i termini che impediscono a x di restare da sola.",
            640.0,
            349.0,
            17,
            MUTED,
        );
    }

    let salt = app.stations[station_index].steps.len() + station_index * 2 + app.room;
    let choices = operation_choices(equation, salt);
    let recommended = if app.hint_visible {
        recommended_operation(equation)
    } else {
        None
    };
    for (index, operation) in choices.iter().copied().enumerate() {
        let rect = Rect::new(180.0 + index as f32 * 310.0, 376.0, 280.0, 116.0);
        if draw_operation_card(rect, operation, mouse, recommended == Some(operation)) {
            app.apply_station_operation(station_index, operation);
            return;
        }
    }

    if draw_button(
        Rect::new(180.0, 527.0, 250.0, 46.0),
        "Chiedi a Bit (H)",
        mouse,
        ButtonStyle::Secondary,
        true,
    ) {
        app.request_hint(station_index);
    }
    if draw_button(
        Rect::new(465.0, 527.0, 170.0, 46.0),
        "Annulla",
        mouse,
        ButtonStyle::Ghost,
        !app.stations[station_index].steps.is_empty(),
    ) {
        app.undo_station_step(station_index);
    }
    if draw_button(
        Rect::new(670.0, 527.0, 170.0, 46.0),
        "Ricomincia",
        mouse,
        ButtonStyle::Ghost,
        true,
    ) {
        app.reset_station(station_index);
    }
    draw_text(
        format!("Passaggi: {}", app.stations[station_index].steps.len()),
        890.0,
        558.0,
        17.0,
        MUTED,
    );

    if let Some(feedback) = &app.puzzle_feedback {
        text_centered(feedback, 640.0, 619.0, 17, PRIMARY_DARK);
    } else if let Some(step) = app.stations[station_index].steps.last() {
        text_centered(
            &format!("Ultimo passaggio: {}  =>  {}", step.operation, step.after),
            640.0,
            619.0,
            16,
            MUTED,
        );
    }
}

fn draw_puzzle_balance(equation: Equation) {
    let metal = Color::new(0.36, 0.42, 0.54, 1.0);
    draw_line(640.0, 244.0, 640.0, 306.0, 7.0, metal);
    draw_triangle(
        Vec2::new(610.0, 326.0),
        Vec2::new(670.0, 326.0),
        Vec2::new(640.0, 294.0),
        metal,
    );
    draw_line(410.0, 246.0, 870.0, 246.0, 6.0, PRIMARY_DARK);
    draw_circle(640.0, 246.0, 9.0, TEAL);
    for center_x in [430.0, 850.0] {
        draw_line(center_x, 250.0, center_x - 55.0, 290.0, 2.0, metal);
        draw_line(center_x, 250.0, center_x + 55.0, 290.0, 2.0, metal);
    }
    draw_rectangle(295.0, 288.0, 270.0, 43.0, Color::new(0.85, 0.96, 0.95, 1.0));
    draw_rectangle(715.0, 288.0, 270.0, 43.0, Color::new(0.89, 0.91, 0.99, 1.0));
    text_centered(&equation.left.to_string(), 430.0, 317.0, 22, INK);
    text_centered(&equation.right.to_string(), 850.0, 317.0, 22, INK);
}

fn draw_operation_card(rect: Rect, operation: Operation, mouse: Vec2, recommended: bool) -> bool {
    let hovered = rect.contains(mouse);
    let background = if hovered {
        Color::new(0.89, 0.92, 1.0, 1.0)
    } else {
        Color::new(0.95, 0.965, 1.0, 1.0)
    };
    draw_rectangle(
        rect.x + 3.0,
        rect.y + 5.0,
        rect.w,
        rect.h,
        Color::new(0.15, 0.20, 0.32, 0.13),
    );
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, background);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if recommended { 5.0 } else { 2.0 },
        if recommended { GOLD } else { PRIMARY },
    );
    let (title, subtitle) = operation_card_text(operation);
    text_centered(&title, rect.x + rect.w / 2.0, rect.y + 50.0, 25, INK);
    text_centered(subtitle, rect.x + rect.w / 2.0, rect.y + 82.0, 16, MUTED);
    if recommended {
        text_centered(
            "CONSIGLIATA DA BIT",
            rect.x + rect.w / 2.0,
            rect.y + 105.0,
            12,
            PRIMARY_DARK,
        );
    }
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_puzzle_success(app: &mut App, station_index: usize, mouse: Vec2) {
    let pulse = ((get_time() as f32 * 4.0).sin() + 1.0) * 5.0;
    draw_circle(
        640.0,
        200.0,
        52.0 + pulse,
        Color::new(0.20, 0.75, 0.44, 0.15),
    );
    draw_circle(640.0, 200.0, 43.0, SUCCESS);
    draw_line(619.0, 200.0, 634.0, 215.0, 7.0, WHITE);
    draw_line(634.0, 215.0, 665.0, 181.0, 7.0, WHITE);
    text_centered("CIRCUITO RIATTIVATO!", 640.0, 296.0, 32, SUCCESS);
    text_centered(
        "L'energia scorre di nuovo nella stanza.",
        640.0,
        334.0,
        20,
        MUTED,
    );
    text_centered(
        &format!(
            "x = {}",
            app.stations[station_index]
                .equation
                .solution()
                .unwrap_or_default()
        ),
        640.0,
        407.0,
        48,
        INK,
    );
    text_centered(
        &format!(
            "Risolto in {} passaggi  |  Aiuti: {}",
            app.stations[station_index].steps.len(),
            app.stations[station_index].hints_used
        ),
        640.0,
        449.0,
        18,
        PRIMARY_DARK,
    );
    if draw_button(
        Rect::new(430.0, 500.0, 420.0, 56.0),
        "Continua l'avventura",
        mouse,
        ButtonStyle::Primary,
        true,
    ) {
        app.close_puzzle();
    }
    if let Some(notice) = &app.save_notice {
        text_centered(notice, 640.0, 612.0, 16, ERROR);
    } else {
        text_centered("Progresso salvato.", 640.0, 612.0, 16, MUTED);
    }
}

fn draw_victory(app: &mut App, mouse: Vec2) {
    draw_intro_background();
    for index in 0..12 {
        let x = 90.0 + index as f32 * 100.0;
        let y = 115.0 + (index % 3) as f32 * 42.0;
        draw_circle(x, y, 7.0, if index % 2 == 0 { GOLD } else { TEAL });
    }
    text_centered("IL NUCLEO E' ACCESO!", 640.0, 170.0, 45, WHITE);
    text_centered(
        "Nova e Bit hanno riportato l'energia nel laboratorio.",
        640.0,
        217.0,
        22,
        TEAL,
    );
    draw_panel(Rect::new(300.0, 265.0, 680.0, 250.0));
    text_centered("MISSIONE COMPLETATA", 640.0, 317.0, 25, PRIMARY_DARK);
    text_centered("18 / 18 moduli riattivati", 640.0, 374.0, 31, INK);
    text_centered(
        &format!(
            "Ripasso {}/6  |  Allenamento {}/6  |  Sfida {}/6",
            app.progress.completed_for(Difficulty::Ripasso),
            app.progress.completed_for(Difficulty::Allenamento),
            app.progress.completed_for(Difficulty::Sfida)
        ),
        640.0,
        414.0,
        18,
        MUTED,
    );
    text_centered(
        "Hai risolto ogni equazione mantenendo l'equilibrio.",
        640.0,
        467.0,
        18,
        INK,
    );
    if draw_button(
        Rect::new(465.0, 558.0, 350.0, 54.0),
        "Torna al menu",
        mouse,
        ButtonStyle::Primary,
        true,
    ) {
        app.sounds.play(SoundEffect::Click);
        app.screen = Screen::Intro;
    }
    text_centered("Grazie per aver giocato!", 640.0, 662.0, 18, WHITE);
    text_centered(app.sounds.status(), 640.0, 695.0, 14, WHITE);
}

#[derive(Clone, Copy)]
enum ButtonStyle {
    Primary,
    Secondary,
    Ghost,
    Dark,
}

fn draw_panel(rect: Rect) {
    draw_rectangle(
        rect.x + 5.0,
        rect.y + 7.0,
        rect.w,
        rect.h,
        Color::new(0.02, 0.03, 0.08, 0.22),
    );
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, PANEL);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BORDER);
}

fn draw_button(rect: Rect, label: &str, mouse: Vec2, style: ButtonStyle, enabled: bool) -> bool {
    let hovered = enabled && rect.contains(mouse);
    let (mut background, mut foreground, border) = match style {
        ButtonStyle::Primary => (PRIMARY, WHITE, PRIMARY_DARK),
        ButtonStyle::Secondary => (Color::new(0.91, 0.93, 0.99, 1.0), PRIMARY_DARK, PRIMARY),
        ButtonStyle::Ghost => (PANEL, INK, BORDER),
        ButtonStyle::Dark => (
            Color::new(0.10, 0.14, 0.23, 1.0),
            WHITE,
            Color::new(0.35, 0.42, 0.57, 1.0),
        ),
    };
    if !enabled {
        background = Color::new(0.90, 0.91, 0.93, 1.0);
        foreground = MUTED;
    } else if hovered {
        background = match style {
            ButtonStyle::Primary => PRIMARY_DARK,
            ButtonStyle::Secondary => Color::new(0.83, 0.87, 0.98, 1.0),
            ButtonStyle::Ghost => Color::new(0.93, 0.95, 0.99, 1.0),
            ButtonStyle::Dark => Color::new(0.18, 0.24, 0.36, 1.0),
        };
    }

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, background);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, border);
    let font_size = if label.len() > 21 { 16 } else { 19 };
    text_centered(
        label,
        rect.x + rect.w / 2.0,
        rect.y + rect.h / 2.0 + font_size as f32 * 0.34,
        font_size,
        foreground,
    );
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn text_centered(text: &str, center_x: f32, baseline_y: f32, font_size: u16, color: Color) {
    let dimensions = measure_text(text, None, font_size, 1.0);
    draw_text(
        text,
        center_x - dimensions.width / 2.0,
        baseline_y,
        font_size as f32,
        color,
    );
}

fn draw_wrapped_text(
    text: &str,
    x: f32,
    baseline_y: f32,
    max_width: f32,
    font_size: u16,
    line_height: f32,
    color: Color,
) {
    let mut line = String::new();
    let mut y = baseline_y;
    for source_line in text.lines() {
        for word in source_line.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if measure_text(&candidate, None, font_size, 1.0).width > max_width && !line.is_empty()
            {
                draw_text(&line, x, y, font_size as f32, color);
                y += line_height;
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            draw_text(&line, x, y, font_size as f32, color);
            y += line_height;
            line.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_keeps_the_origin_at_the_top_left() {
        let camera = game_camera();
        let matrix = camera.matrix();
        let top_left = matrix.transform_point3(Vec3::new(0.0, 0.0, 0.0));
        let bottom_right = matrix.transform_point3(Vec3::new(VIEW_WIDTH, VIEW_HEIGHT, 0.0));

        assert!((top_left.x + 1.0).abs() < 0.0001);
        assert!((top_left.y - 1.0).abs() < 0.0001);
        assert!((bottom_right.x - 1.0).abs() < 0.0001);
        assert!((bottom_right.y + 1.0).abs() < 0.0001);
    }

    #[test]
    fn every_puzzle_offers_three_equivalent_cards_including_a_useful_one() {
        for exercise in EXERCISES {
            let mut equation = exercise.equation;
            let plan = solution_plan(equation).unwrap();
            for expected in plan {
                // 27 sali coprono tutte le rotazioni e tutti gli ordinamenti delle carte.
                for salt in 0..27 {
                    let choices = operation_choices(equation, salt);
                    assert_eq!(choices.len(), 3, "Carte insufficienti per {equation}");
                    assert!(
                        choices.contains(&expected),
                        "Manca il passaggio utile per {equation}"
                    );

                    for operation in choices {
                        let transformed = equation.apply(operation).unwrap_or_else(|error| {
                            panic!("Carta non valida per {equation}: {operation}, {error:?}")
                        });
                        let x = exercise.expected_solution;
                        assert_eq!(
                            transformed.left.x * x + transformed.left.constant,
                            transformed.right.x * x + transformed.right.constant,
                            "La carta '{operation}' non conserva la soluzione di {equation}"
                        );
                    }
                }
                equation = equation.apply(expected).unwrap();
            }
            assert_eq!(equation.solution(), Some(exercise.expected_solution));
        }
    }

    #[test]
    fn adventure_resumes_at_the_first_room_with_unfinished_modules() {
        let mut progress = Progress::default();
        assert_eq!(first_open_room(&progress), Some(0));
        for index in 0..STATIONS_PER_ROOM {
            progress.mark_completed(index);
        }
        assert_eq!(first_open_room(&progress), Some(1));
        for index in 0..EXERCISE_COUNT {
            progress.mark_completed(index);
        }
        assert_eq!(first_open_room(&progress), None);
    }
}
