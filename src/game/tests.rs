use super::*;

fn playing(snake: Snake, apple: Option<Position>, score: u32) -> Game {
    Game {
        snake,
        apple,
        score,
        status: Status::Playing,
        wanted: VecDeque::new(),
    }
}

fn over(snake: Snake, wanted: VecDeque<Direction>) -> Game {
    Game {
        snake,
        apple: None,
        score: 7,
        status: Status::Over,
        wanted,
    }
}

fn won() -> Game {
    Game {
        snake: snake_covering_the_grid(),
        apple: None,
        score: 397,
        status: Status::Won,
        wanted: VecDeque::new(),
    }
}

fn snake_heading_right_at(x: i32, y: i32) -> Snake {
    Snake::new(Position { x, y }, 3, Direction::Right)
}

fn direction_along_row(y: i32) -> Direction {
    if y % 2 == 0 {
        Direction::Right
    } else {
        Direction::Left
    }
}

fn snake_covering_the_grid() -> Snake {
    let mut snake = Snake::new(Position { x: 0, y: 0 }, 1, Direction::Right);
    for y in 0..HEIGHT {
        if y > 0 {
            snake = snake.turn(Direction::Down).grow();
        }

        snake = snake.turn(direction_along_row(y));
        for _ in 1..WIDTH {
            snake = snake.grow();
        }
    }

    snake
}

#[test]
fn snake_covering_the_grid_leaves_no_free_cell() {
    let game = playing(snake_covering_the_grid(), None, 397);

    assert!(game.free_cells().is_empty());
}

#[test]
fn place_apple_puts_the_apple_on_the_free_cell_the_pick_chooses() {
    let game = Game::new().place_apple(|_| 2);

    assert_eq!(game.apple, Some(Position { x: 2, y: 0 }));
}

#[test]
fn place_apple_picks_among_every_free_cell() {
    let game = Game::new().place_apple(|free| free - 1);

    assert_eq!(game.apple, Some(Position { x: 19, y: 19 }));
}

#[test]
fn place_apple_keeps_the_apple_of_the_game_without_picking() {
    let apple = Some(Position { x: 1, y: 1 });

    let game = playing(snake_heading_right_at(5, 7), apple, 4).place_apple(|_| unreachable!());

    assert_eq!(game.apple, apple);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn place_apple_on_a_full_grid_wins_the_game_without_picking() {
    let game = playing(snake_covering_the_grid(), None, 397).place_apple(|_| unreachable!());

    assert_eq!(game.status, Status::Won);
    assert_eq!(game.apple, None);
}

#[test]
fn tick_on_a_won_game_returns_it_unchanged() {
    let game = won();
    let segments = game.snake.segments().clone();

    let game = game.tick();

    assert_eq!(*game.snake.segments(), segments);
    assert_eq!(game.score, 397);
    assert_eq!(game.status, Status::Won);
}

#[test]
fn turn_on_a_won_game_keeps_the_direction() {
    let game = won().turn(Direction::Up);

    assert_eq!(game.snake.direction(), Direction::Left);
}

#[test]
fn restart_on_a_won_game_starts_a_new_game() {
    let game = won().restart();

    assert_eq!(*game.snake.segments(), *Game::new().snake.segments());
    assert_eq!(game.score, 0);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn new_game_has_the_starting_snake() {
    let game = Game::new();

    assert_eq!(
        *game.snake.segments(),
        [
            Position { x: 10, y: 10 },
            Position { x: 9, y: 10 },
            Position { x: 8, y: 10 },
        ]
    );
    assert_eq!(game.snake.direction(), Direction::Right);
}

#[test]
fn new_game_has_a_score_of_0_and_is_playing() {
    let game = Game::new();

    assert_eq!(game.score, 0);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn new_game_has_no_apple() {
    assert_eq!(Game::new().apple, None);
}

#[test]
fn tick_without_apple_moves_the_snake() {
    let game = Game::new().tick();

    assert_eq!(
        *game.snake.segments(),
        [
            Position { x: 11, y: 10 },
            Position { x: 10, y: 10 },
            Position { x: 9, y: 10 },
        ]
    );
    assert_eq!(game.score, 0);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn tick_beside_the_apple_keeps_the_apple_and_the_length() {
    let apple = Some(Position { x: 5, y: 5 });

    let game = playing(snake_heading_right_at(10, 10), apple, 4).tick();

    assert_eq!(game.snake.segments().len(), 3);
    assert_eq!(game.score, 4);
    assert_eq!(game.apple, apple);
}

#[test]
fn tick_onto_the_apple_grows_the_snake() {
    let apple = Some(Position { x: 11, y: 10 });

    let game = playing(snake_heading_right_at(10, 10), apple, 4).tick();

    assert_eq!(
        *game.snake.segments(),
        [
            Position { x: 11, y: 10 },
            Position { x: 10, y: 10 },
            Position { x: 9, y: 10 },
            Position { x: 8, y: 10 },
        ]
    );
}

#[test]
fn tick_onto_the_apple_adds_1_to_the_score_and_removes_the_apple() {
    let apple = Some(Position { x: 11, y: 10 });

    let game = playing(snake_heading_right_at(10, 10), apple, 4).tick();

    assert_eq!(game.score, 5);
    assert_eq!(game.apple, None);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn tick_onto_the_last_cell_of_the_grid_keeps_playing() {
    let game = playing(snake_heading_right_at(18, 10), None, 0).tick();

    assert_eq!(game.status, Status::Playing);
}

#[test]
fn tick_into_the_right_wall_ends_the_game() {
    let game = playing(snake_heading_right_at(19, 10), None, 0).tick();

    assert_eq!(game.status, Status::Over);
}

#[test]
fn game_over_keeps_the_snake_after_the_fatal_step() {
    let game = playing(snake_heading_right_at(19, 10), None, 0).tick();

    assert_eq!(game.snake.head(), Position { x: 20, y: 10 });
}

#[test]
fn tick_into_the_top_wall_ends_the_game() {
    let snake = Snake::new(Position { x: 10, y: 0 }, 3, Direction::Up);

    let game = playing(snake, None, 0).tick();

    assert_eq!(game.status, Status::Over);
}

#[test]
fn tick_into_the_left_wall_ends_the_game() {
    let snake = Snake::new(Position { x: 0, y: 10 }, 3, Direction::Left);

    let game = playing(snake, None, 0).tick();

    assert_eq!(game.status, Status::Over);
}

#[test]
fn tick_into_the_bottom_wall_ends_the_game() {
    let snake = Snake::new(
        Position {
            x: 10,
            y: HEIGHT - 1,
        },
        3,
        Direction::Down,
    );

    let game = playing(snake, None, 0).tick();

    assert_eq!(game.status, Status::Over);
}

/// A snake one cell away from each wall, heading to it, with the cell along that wall in front of it.
fn snakes_before_each_wall() -> [(Snake, Position); 4] {
    let middle = 10;

    [
        (
            Snake::new(
                Position {
                    x: WIDTH - 2,
                    y: middle,
                },
                3,
                Direction::Right,
            ),
            Position {
                x: WIDTH - 1,
                y: middle,
            },
        ),
        (
            Snake::new(Position { x: 1, y: middle }, 3, Direction::Left),
            Position { x: 0, y: middle },
        ),
        (
            Snake::new(Position { x: middle, y: 1 }, 3, Direction::Up),
            Position { x: middle, y: 0 },
        ),
        (
            Snake::new(
                Position {
                    x: middle,
                    y: HEIGHT - 2,
                },
                3,
                Direction::Down,
            ),
            Position {
                x: middle,
                y: HEIGHT - 1,
            },
        ),
    ]
}

#[test]
fn eating_the_apple_along_a_wall_grows_the_snake_and_keeps_playing() {
    for (snake, edge) in snakes_before_each_wall() {
        let direction = snake.direction();

        let game = playing(snake, Some(edge), 0).tick();

        assert_eq!(game.status, Status::Playing, "heading {direction:?}");
        assert_eq!(game.snake.head(), edge, "heading {direction:?}");
        assert_eq!(game.snake.segments().len(), 4, "heading {direction:?}");
        assert_eq!(game.score, 1, "heading {direction:?}");
    }
}

#[test]
fn the_snake_dies_against_each_wall_after_eating_the_apple_along_it() {
    for (snake, edge) in snakes_before_each_wall() {
        let direction = snake.direction();

        let game = playing(snake, Some(edge), 0).tick().tick();

        assert_eq!(game.status, Status::Over, "heading {direction:?}");
        assert_eq!(game.score, 1, "heading {direction:?}");
    }
}

#[test]
fn tick_onto_the_snake_ends_the_game() {
    let snake = Snake::new(Position { x: 10, y: 10 }, 5, Direction::Right)
        .turn(Direction::Up)
        .step()
        .turn(Direction::Left)
        .step()
        .turn(Direction::Down);

    let game = playing(snake, None, 0).tick();

    assert_eq!(game.status, Status::Over);
}

#[test]
fn tick_onto_the_cell_the_tail_leaves_keeps_playing() {
    let snake = Snake::new(Position { x: 10, y: 10 }, 4, Direction::Right)
        .turn(Direction::Up)
        .step()
        .turn(Direction::Left)
        .step()
        .turn(Direction::Down);

    let game = playing(snake, None, 0).tick();

    assert_eq!(game.status, Status::Playing);
}

#[test]
fn tick_on_a_game_over_returns_it_unchanged() {
    let apple = Some(Position { x: 3, y: 3 });
    let game = Game {
        snake: snake_heading_right_at(10, 10),
        apple,
        score: 7,
        status: Status::Over,
        wanted: VecDeque::new(),
    };
    let segments = game.snake.segments().clone();

    let game = game.tick();

    assert_eq!(*game.snake.segments(), segments);
    assert_eq!(game.apple, apple);
    assert_eq!(game.score, 7);
    assert_eq!(game.status, Status::Over);
}

#[test]
fn new_game_has_397_free_cells() {
    assert_eq!(Game::new().free_cells().len(), 397);
}

#[test]
fn free_cells_are_not_under_the_snake() {
    let game = Game::new();

    let free = game.free_cells();

    assert!(game.snake.segments().iter().all(|s| !free.contains(s)));
}

#[test]
fn free_cells_are_exactly_the_cells_off_the_snake() {
    let snake = Snake::new(Position { x: 5, y: 7 }, 4, Direction::Up)
        .turn(Direction::Right)
        .step();
    let game = playing(snake, None, 0);

    let free = game.free_cells();

    assert_eq!(free.len(), (WIDTH * HEIGHT) as usize - 4);

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let cell = Position { x, y };
            let under_the_snake = game.snake.segments().contains(&cell);

            assert_eq!(free.contains(&cell), !under_the_snake, "cell {cell:?}");
        }
    }
}

#[test]
fn with_apple_places_the_apple() {
    let apple = Position { x: 3, y: 4 };

    let game = Game::new().with_apple(apple);

    assert_eq!(game.apple, Some(apple));
}

#[test]
fn with_apple_keeps_the_rest_of_the_game() {
    let old_apple = Some(Position { x: 1, y: 1 });
    let game = playing(snake_heading_right_at(5, 7), old_apple, 4);
    let segments = game.snake.segments().clone();

    let game = game.with_apple(Position { x: 3, y: 4 });

    assert_eq!(*game.snake.segments(), segments);
    assert_eq!(game.snake.direction(), Direction::Right);
    assert_eq!(game.score, 4);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn turn_points_the_snake_to_the_direction() {
    let game = Game::new().turn(Direction::Up);

    assert_eq!(game.snake.direction(), Direction::Up);
}

#[test]
fn turn_keeps_the_rest_of_the_game() {
    let apple = Some(Position { x: 1, y: 1 });
    let game = playing(snake_heading_right_at(5, 7), apple, 4);
    let segments = game.snake.segments().clone();

    let game = game.turn(Direction::Down);

    assert_eq!(*game.snake.segments(), segments);
    assert_eq!(game.apple, apple);
    assert_eq!(game.score, 4);
    assert_eq!(game.status, Status::Playing);
}

#[test]
fn turn_to_the_opposite_then_tick_keeps_going_straight() {
    let game = Game::new().turn(Direction::Left).tick();

    assert_eq!(game.status, Status::Playing);
    assert_eq!(game.snake.head(), Position { x: 11, y: 10 });
}

#[test]
fn turn_on_a_game_over_keeps_the_direction() {
    let game = over(snake_heading_right_at(10, 10), VecDeque::new()).turn(Direction::Up);

    assert_eq!(game.snake.direction(), Direction::Right);
}

#[test]
fn want_keeps_the_direction_until_the_tick() {
    let game = Game::new().want(Direction::Up);

    assert_eq!(game.snake.direction(), Direction::Right);
    assert_eq!(game.wanted, [Direction::Up]);
}

#[test]
fn two_turns_wanted_between_two_ticks_are_played_on_two_ticks_in_order() {
    let game = Game::new().want(Direction::Up).want(Direction::Left);

    let game = game.tick();
    assert_eq!(game.snake.direction(), Direction::Up);
    assert_eq!(game.snake.head(), Position { x: 10, y: 9 });

    let game = game.tick();
    assert_eq!(game.snake.direction(), Direction::Left);
    assert_eq!(game.snake.head(), Position { x: 9, y: 9 });
}

#[test]
fn tick_without_a_wanted_turn_keeps_the_direction() {
    let game = Game::new().want(Direction::Up).tick().tick();

    assert_eq!(game.snake.direction(), Direction::Up);
    assert_eq!(game.snake.head(), Position { x: 10, y: 8 });
}

#[test]
fn a_wanted_u_turn_is_ignored_without_delaying_the_next_turn() {
    let game = Game::new().want(Direction::Left).want(Direction::Up).tick();

    assert_eq!(game.snake.direction(), Direction::Up);
    assert_eq!(game.snake.head(), Position { x: 10, y: 9 });
}

#[test]
fn a_u_turn_from_the_last_wanted_turn_is_ignored() {
    let game = Game::new().want(Direction::Up).want(Direction::Down);

    assert_eq!(game.wanted, [Direction::Up]);
}

#[test]
fn wanting_the_current_direction_does_not_delay_the_next_turn() {
    let game = Game::new()
        .want(Direction::Right)
        .want(Direction::Up)
        .tick();

    assert_eq!(game.snake.direction(), Direction::Up);
}

#[test]
fn tick_turns_to_the_wanted_direction_then_steps() {
    let game = Game::new().want(Direction::Up).tick();

    assert_eq!(game.snake.direction(), Direction::Up);
    assert_eq!(game.snake.head(), Position { x: 10, y: 9 });
}

#[test]
fn tick_forgets_the_wanted_direction() {
    let game = Game::new().want(Direction::Up).tick();

    assert!(game.wanted.is_empty());
}

#[test]
fn restart_on_a_game_over_starts_a_new_game_without_wanted_direction() {
    let game = over(
        snake_heading_right_at(19, 3),
        VecDeque::from([Direction::Up]),
    )
    .restart();

    assert_eq!(*game.snake.segments(), *Game::new().snake.segments());
    assert_eq!(game.snake.direction(), Direction::Right);
    assert_eq!(game.score, 0);
    assert_eq!(game.status, Status::Playing);
    assert!(game.wanted.is_empty());
}

#[test]
fn restart_while_playing_keeps_the_game() {
    let game = playing(snake_heading_right_at(5, 7), None, 4).want(Direction::Up);
    let segments = game.snake.segments().clone();

    let game = game.restart();

    assert_eq!(*game.snake.segments(), segments);
    assert_eq!(game.score, 4);
    assert_eq!(game.status, Status::Playing);
    assert_eq!(game.wanted, [Direction::Up]);
}

#[test]
fn snake_lends_the_snake_of_the_game() {
    let game = playing(snake_heading_right_at(5, 7), None, 0);

    assert_eq!(game.snake().segments(), game.snake.segments());
    assert_eq!(game.snake().direction(), Direction::Right);
}

#[test]
fn apple_is_none_without_apple() {
    assert_eq!(Game::new().apple(), None);
}

#[test]
fn apple_returns_the_placed_apple() {
    let apple = Position { x: 3, y: 4 };

    assert_eq!(Game::new().with_apple(apple).apple(), Some(apple));
}

#[test]
fn score_of_a_new_game_is_0() {
    assert_eq!(Game::new().score(), 0);
}

#[test]
fn score_returns_the_score_of_the_game() {
    let game = playing(snake_heading_right_at(5, 7), None, 4);

    assert_eq!(game.score(), 4);
}

#[test]
fn status_of_a_new_game_is_playing() {
    assert_eq!(Game::new().status(), Status::Playing);
}

#[test]
fn status_is_over_after_a_tick_into_a_wall() {
    let game = playing(snake_heading_right_at(19, 10), None, 0).tick();

    assert_eq!(game.status(), Status::Over);
}
