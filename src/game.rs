//! Handles the game's turn loop.
//!
//! This module is the only place that knows the order that things will happen.

/// Make sure to include the required files

/// One full turn. Any `Err` ends the game.
fn play_turn(state: &mut GameState) -> Result<(), GameOver> {
    /// Clean up the state (set everything to 0 if negative)
    /// Apply doctors bill if needed
    /// Print the current status


    /// Get the new turn choice, then run that choice


    /// Get the new eating level
    /// Calculate mileage for this turn


    /// Handle the rider encounter possibility


    /// Check for random event and apply event if needed


    /// Cross the mountains


    Ok(())
}

/// Plays one whole game.
pub fn run() {
    /// Needs to show the instructions, get the shooting skill,
    /// starting purchases, then the game loop, running each turn

    /// It should run a new turn until either a game over is encountered, or mileage has reached 2040


    /// LOOP
    ///    IF Err(cause) <-- play_turn(REF MUT state) THEN
    ///        resolve_ending(REF state, cause)
    ///        RETURN
    ///    IF state.milage GREATER OR EQUAL TO 2040 THEN
    ///        arrive_at_oregon_city(REF MUT state)
    ///    IF Err(cause) <-- advance_turn_date(REF MUT state) THEN
    ///        resolve_ending(REF state, cause)
    ///        RETURN
}
