use super::*;

fn turns(direction: Direction, together: usize, count: usize) -> Vec<usize> {
    let order = Order {
        direction,
        together,
        mirror: false,
    };
    (0..count)
        .map(|index| order.place(index, count).turn)
        .collect()
}

#[test]
fn each_direction_gives_every_light_its_turn() {
    assert_eq!(turns(Direction::Forward, 1, 4), [0, 1, 2, 3]);
    assert_eq!(turns(Direction::Backward, 1, 4), [3, 2, 1, 0]);
    assert_eq!(turns(Direction::Out, 1, 6), [2, 1, 0, 0, 1, 2]);
    assert_eq!(turns(Direction::In, 1, 5), [0, 1, 2, 1, 0]);
}

#[test]
fn mixed_uses_every_turn_once() {
    let mut mixed = turns(Direction::Mixed, 1, 9);
    assert_ne!(mixed, turns(Direction::Forward, 1, 9));
    mixed.sort_unstable();
    assert_eq!(mixed, turns(Direction::Forward, 1, 9));
}

#[test]
fn lights_can_go_two_by_two() {
    assert_eq!(turns(Direction::Forward, 2, 5), [0, 0, 1, 1, 2]);
}

#[test]
fn a_mirror_turns_the_second_half() {
    let order = Order {
        mirror: true,
        ..Order::default()
    };
    let sides: Vec<f64> = (0..5).map(|index| order.side(index, 5)).collect();
    assert_eq!(sides, [1.0, 1.0, 1.0, -1.0, -1.0]);
}
