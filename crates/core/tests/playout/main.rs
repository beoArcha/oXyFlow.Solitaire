//! Random playouts over every variant: the contract checks every game must keep, the options it
//! offers, the forced finish and the kinds of moves it plays.

mod contract;
#[path = "../support/forced_finish.rs"]
mod forced_finish;
mod kinds;
mod options;

use oxysol_core::GameFamily;

#[test]
fn klondike_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Klondike);
}

#[test]
fn spider_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Spider);
}

#[test]
fn freecell_playouts_keep_the_contract() {
    contract::run_family(GameFamily::FreeCell);
}

#[test]
fn pyramid_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Pyramid);
}

#[test]
fn yukon_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Yukon);
}

#[test]
fn scorpion_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Scorpion);
}

#[test]
fn golf_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Golf);
}

#[test]
fn tripeaks_playouts_keep_the_contract() {
    contract::run_family(GameFamily::TriPeaks);
}

#[test]
fn canfield_playouts_keep_the_contract() {
    contract::run_family(GameFamily::Canfield);
}

#[test]
fn belle_lucie_playouts_keep_the_contract() {
    contract::run_family(GameFamily::BelleLucie);
}

#[test]
fn monte_carlo_playouts_keep_the_contract() {
    contract::run_family(GameFamily::MonteCarlo);
}
