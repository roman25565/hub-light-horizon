fn enable_once(game: &mut Game<'_>) {
    if hub_light::take_request() && !game.settings.extras.dynamic_lights {
        game.settings.extras.dynamic_lights = true;
        game.settings.save(&Game::options_path());
    }
}
