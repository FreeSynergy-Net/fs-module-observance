//! Runs the conformance rows of the crate over every registered system and both computus objects.

use fs_module_observance_calendar_systems::{CalendarSystem, Orthodox, Western, kit};

#[test]
fn every_registered_system_passes_the_kit() {
    let mut count = 0;
    for system in CalendarSystem::all() {
        kit::check_system(system.system());
        count += 1;
    }
    assert_eq!(
        count, 15,
        "the registry lists the fifteen systems of the cut"
    );
}

#[test]
fn both_computus_objects_pass_the_kit() {
    kit::check_computus(&Western);
    kit::check_computus(&Orthodox);
}
