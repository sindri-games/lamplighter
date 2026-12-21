//! Play the opening from the real title, including a mid-expedition reload.
use lamplighter::project;
use sindri_platform::{InputEvent, Key, MemorySaves};
use sindri_runtime::ProjectRun;

fn step(run: &mut ProjectRun) {
    let notes = run.step(1.0 / 60.0).unwrap().notes();
    assert!(notes.is_empty(), "{notes:?}");
}

fn hold(run: &mut ProjectRun, key: Key, frames: usize) {
    run.key(key, true);
    for _ in 0..frames {
        step(run);
    }
    run.key(key, false);
    step(run);
    run.present().unwrap();
}

fn confirm(run: &mut ProjectRun) {
    hold(run, Key::Enter, 1);
}

fn stage(run: &ProjectRun, expected: f64) {
    let actual = run.session.saves().number("bellwater.stage", -1.0);
    assert!(
        (actual - expected).abs() < 0.01,
        "stage {actual}, expected {expected}"
    );
}

fn reload(run: &ProjectRun) -> ProjectRun {
    let doc = run.session.saves().to_document();
    let mut next = ProjectRun::open(&project(), [960.0, 540.0]).unwrap();
    next.session
        .keep_saves_in(Box::new(MemorySaves::holding(doc)));
    step(&mut next);
    next
}

#[test]
fn rebuild_after_a_trip_to_alder_wood() {
    let mut run = ProjectRun::open(&project(), [960.0, 540.0]).unwrap();
    step(&mut run);
    confirm(&mut run);
    stage(&run, 0.0);
    let keeper = run
        .world
        .entities()
        .find(|(_, e)| e.name.as_deref() == Some("keeper"))
        .unwrap()
        .0;
    let start = run.position(keeper)[1];
    for _ in 0..60 {
        step(&mut run);
    }
    assert!(run.position(keeper)[1] > start + 1.0);
    confirm(&mut run);
    hold(&mut run, Key::W, 110);
    assert!(run.position(keeper)[0] < 0.0);
    confirm(&mut run);
    stage(&run, 2.0);
    hold(&mut run, Key::S, 148);
    confirm(&mut run);
    assert!(run.position(keeper)[0] < -50.0);
    hold(&mut run, Key::W, 44);
    confirm(&mut run);
    assert!(run.session.saves().flag("bellwater.rowan", false));
    hold(&mut run, Key::A, 56);
    confirm(&mut run);
    assert!(run.session.saves().flag("bellwater.timber", false));
    let mut run = reload(&run);
    confirm(&mut run);
    let keeper = run
        .world
        .entities()
        .find(|(_, e)| e.name.as_deref() == Some("keeper"))
        .unwrap()
        .0;
    assert!(run.position(keeper)[0] < -50.0);
    hold(&mut run, Key::W, 44);
    hold(&mut run, Key::D, 56);
    confirm(&mut run);
    assert!(run.session.saves().flag("bellwater.stone", false));
    hold(&mut run, Key::S, 60);
    confirm(&mut run);
    hold(&mut run, Key::W, 34);
    confirm(&mut run);
    stage(&run, 3.0);
    hold(&mut run, Key::W, 73);
    confirm(&mut run);
    let rowan = run
        .world
        .entities()
        .find(|(_, e)| e.name.as_deref() == Some("rowan"))
        .unwrap()
        .1;
    assert_eq!(
        rowan.components["sindri.animation.sprite"]["playing"],
        "work"
    );
    for _ in 0..165 {
        step(&mut run);
    }
    stage(&run, 4.0);
    hold(&mut run, Key::W, 24);
    assert!(run.position(keeper)[0] > 90.0);
    let mut run = reload(&run);
    hold(&mut run, Key::ArrowDown, 1);
    confirm(&mut run);
    confirm(&mut run);
    stage(&run, 4.0);
    assert!(run.entity("option0").is_some());
}

#[test]
fn tap_new_game_in_portrait() {
    let mut run = ProjectRun::open(&project(), [390.0, 844.0]).unwrap();
    step(&mut run);
    run.present().unwrap();
    let [x, y] = run.on_screen(run.entity("option0").unwrap()).unwrap();
    run.input.apply(InputEvent::TouchStarted { id: 1, x, y });
    step(&mut run);
    run.input.apply(InputEvent::TouchEnded { id: 1 });
    step(&mut run);
    step(&mut run);
    stage(&run, 0.0);
}

#[test]
fn legacy_decor_survives_continue_and_requires_confirmation_to_replace() {
    use sindri_core::{SaveStore, SaveValue};
    let mut saved = SaveStore::default();
    saved.set("home.v1.7", SaveValue::Text("fern".into()));
    let mut run = ProjectRun::open(&project(), [390.0, 844.0]).unwrap();
    run.session
        .keep_saves_in(Box::new(MemorySaves::holding(saved.to_document())));
    step(&mut run);
    confirm(&mut run);
    assert_eq!(run.tagged("home-piece").len(), 1);
    let mut run = reload(&run);
    hold(&mut run, Key::ArrowDown, 1);
    confirm(&mut run);
    assert_eq!(run.session.saves().text("home.v1.7", ""), "fern");
    hold(&mut run, Key::ArrowDown, 1);
    confirm(&mut run);
    stage(&run, 0.0);
    assert_eq!(run.session.saves().text("home.v1.7", ""), "");
    assert!(run.tagged("home-piece").is_empty());
}

#[test]
fn search_the_hearth_by_touch() {
    for (size, target) in [
        ([390.0, 844.0], Some([235.0, 300.0])),
        ([900.0, 506.0], Some([490.0, 190.0])),
        ([390.0, 844.0], None),
    ] {
        let mut run = ProjectRun::open(&project(), size).unwrap();
        step(&mut run);
        confirm(&mut run);
        confirm(&mut run);
        hold(&mut run, Key::W, 87);
        for _ in 0..40 {
            step(&mut run);
        }
        run.present().unwrap();
        stage(&run, 1.0);
        let [x, y] = target.unwrap_or_else(|| {
            let (hand, _) = run
                .world
                .entities()
                .find(|(_, e)| e.name.as_deref() == Some("interact"))
                .unwrap();
            run.on_screen(hand).unwrap()
        });
        run.input.apply(InputEvent::TouchStarted { id: 2, x, y });
        step(&mut run);
        run.input.apply(InputEvent::TouchEnded { id: 2 });
        step(&mut run);
        stage(&run, 2.0);
    }
}

#[test]
fn sweep_clears_only_nearby_bramble_and_persists() {
    fn remaining(run: &ProjectRun) -> usize {
        run.tagged("bramble")
            .into_iter()
            .filter(|&id| run.world.is_active(id))
            .count()
    }
    let mut run = ProjectRun::open(&project(), [390.0, 844.0]).unwrap();
    step(&mut run);
    confirm(&mut run);
    confirm(&mut run);
    let before = remaining(&run);
    hold(&mut run, Key::Space, 32);
    let after = remaining(&run);
    assert!((1..before).contains(&after), "{before} -> {after}");
    let mut run = reload(&run);
    confirm(&mut run);
    assert_eq!(remaining(&run), after);
    let mut run = reload(&run);
    hold(&mut run, Key::ArrowDown, 1);
    confirm(&mut run);
    hold(&mut run, Key::ArrowDown, 1);
    confirm(&mut run);
    stage(&run, 0.0);
    assert_eq!(remaining(&run), before);
}
