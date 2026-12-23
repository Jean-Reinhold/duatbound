//! Pupils in the practice yard: one listens, one is stubborn, one sleeps.

use duat_core::Vec2;
use duat_core::run::{Action, Goods, Run, Stage};
use duat_core::world::{Input, Lesson, STEPS_PER_SECOND, World};

/// Does what the current lesson asks for.
fn obey(world: &World, step: u32) -> Input {
    let here = world.player.pos;
    let Some(tutor) = world.tutor() else { return Input::default() };
    let steer = match tutor.lesson {
        // Away from the circle. The first step goes toward the middle, where there is room.
        Lesson::Danger => world.threats.first().map_or(Vec2::ZERO, |threat| {
            (here - threat.at).try_normalize().unwrap_or((-here).normalize_or(Vec2::X))
        }),
        Lesson::Clock => Vec2::from_angle(step as f32 * 0.02),
        _ => world.lesson_target().map_or(Vec2::ZERO, |at| (at - here).normalize_or_zero()),
    };
    Input { steer, dash: tutor.lesson == Lesson::Dash }
}

/// Runs the yard and returns the lessons in the order in which they came.
/// The pupil ignores every lesson for the first `idle` seconds.
fn study(run: &mut Run, idle: f32, most_seconds: u32) -> Vec<Lesson> {
    let mut lessons = Vec::new();
    let mut since = 0;
    for step in 0..most_seconds * STEPS_PER_SECOND {
        let Some(world) = &run.world else { break };
        let lesson = world.tutor().expect("the yard has a tutor").lesson;
        if lessons.last() != Some(&lesson) {
            lessons.push(lesson);
            since = step;
        }
        let awake = (step - since) as f32 > idle * STEPS_PER_SECOND as f32;
        let input = if awake { obey(world, step) } else { Input::default() };
        assert!(world.player.health > 0.0, "nobody dies in {lesson:?}");
        run.tick(input);
    }
    lessons
}

#[test]
fn a_pupil_who_listens_learns_everything_in_order() {
    for seed in 0..16 {
        let mut run = Run::practice(seed);
        assert_eq!(study(&mut run, 0.0, 150), Lesson::ALL, "seed {seed}");
        assert!(matches!(run.stage, Stage::LevelUp { .. }), "seed {seed}: {:?}", run.stage);
    }
}

#[test]
fn a_stubborn_pupil_gets_everything_again_and_survives() {
    for seed in 0..6 {
        let mut run = Run::practice(seed);
        assert_eq!(study(&mut run, 25.0, 480), Lesson::ALL, "seed {seed}");
        assert!(matches!(run.stage, Stage::LevelUp { .. }), "seed {seed}: {:?}", run.stage);
    }
}

#[test]
fn the_first_lesson_waits_for_ever() {
    let mut run = Run::practice(1);
    assert_eq!(study(&mut run, f32::INFINITY, 600), [Lesson::Walk]);
    assert_eq!(run.stage, Stage::Hour);
}

#[test]
fn the_pages_after_the_yard_have_what_the_ferryman_explains() {
    let mut run = Run::practice(3);
    study(&mut run, 0.0, 150);
    run.act(Action::TakeLevelUp(0)).unwrap();
    let Stage::Market(market) = run.stage.clone() else { panic!("{:?}", run.stage) };
    assert!(matches!(market.wares[0].goods, Goods::Weapon(_)));
    assert!(
        market
            .wares
            .iter()
            .any(|ware| matches!(ware.goods, Goods::Relic(relic) if relic.def().sin > 0))
    );
    // The bow and then an upgrade, as the ferryman suggests.
    run.act(Action::Buy(0)).unwrap();
    run.act(Action::Upgrade(0)).unwrap();
    run.act(Action::Depart).unwrap();
    assert_eq!(run.stage, Stage::Over(true));
    assert!(run.world.is_none(), "no hour starts after the tutorial");
}
