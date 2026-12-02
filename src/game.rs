//! Handles the game's turn loop.
//!
//! This module is the only place that knows the order that things will happen.

/// Make sure to include the required files

/// One full turn. Any `Err` ends the game.
use crate::setup::{get_shooting_skill_level,purchase_supplies,advance_turn_date,print_status_table,apply_doctor_bill};
use crate::fort_hunting::turn_menu;
use crate::travel::{choose_eating_level,calculate_daily_mileage,resolve_rider_encounter};
use crate::travel::Hostility;
use crate::events::{cross_mountains,apply_event, roll_random_event, resolve_ending, arrive_at_oregon_city};
use crate::types::{GameState, GameOver};

pub fn play_turn(state: &mut GameState) -> Result<(), GameOver> {
    let d_bill = apply_doctor_bill(state);
    if d_bill != Ok(()){
	return d_bill
    }
    print_status_table(state);
    turn_menu(state);
    let hunger = choose_eating_level(state);
    if hunger == Err(GameOver::Starved){
	return Err(GameOver::Starved)
    }
    calculate_daily_mileage(state);
    let rider = resolve_rider_encounter(state,Hostility::Friendly);
    if rider != Ok(()){
	return rider
    }
    let r_event = apply_event(state,roll_random_event());
    if r_event != Ok(()) {
	return r_event
    }
    let cross = cross_mountains(state);
    if cross != Ok(()) {
	return cross
    } 
    Ok(())
}

/// Plays one whole game.
pub fn run() {

    let mut state: GameState = purchase_supplies(get_shooting_skill_level());
loop{     
let turn = play_turn(&mut state);
match turn{
Ok(()) => continue,
Err(cause) =>{ resolve_ending(&mut state, cause);
		return
},
}
if state.mileage >= 2040.0{
arrive_at_oregon_city(&mut state);
return
}else{     
let turn_date = advance_turn_date(&mut state);
match turn_date{
Ok(()) => continue,
Err(cause) => {resolve_ending(&mut state,cause);
return
},
}
}
}
}
