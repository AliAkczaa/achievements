//! Keep visual order and scroll extents tied to the same set of visible rows.
use super::*;
use crate::game_stats::Category;

type Group = (&'static str, &'static [&'static str]);

fn groups(category: Category) -> &'static [Group] {
    match category {
        Category::Finances => &[
            (
                "stats.finance.group_sales",
                &[
                    "stats.earned_vehicle_sales",
                    "stats.earned_jewelry_sales",
                    "stats.earned_drug_sales",
                    "stats.earned_collectible_sales",
                ],
            ),
            (
                "stats.finance.group_crime",
                &[
                    "stats.earned_robberies",
                    "stats.earned_safe",
                    "stats.earned_tills",
                    "stats.earned_looting",
                    "stats.earned_marked_bills",
                ],
            ),
            (
                "stats.finance.group_other",
                &[
                    "stats.earned_pickups",
                    "stats.earned_tasks",
                    "stats.earned_interest",
                ],
            ),
            (
                "stats.finance.group_vehicles",
                &[
                    "stats.spent_fuel",
                    "stats.spent_garages",
                    "stats.spent_registration",
                    "stats.spent_repairs",
                    "stats.spent_vehicle_mods",
                    "stats.spent_vehicle_recovery",
                ],
            ),
            (
                "stats.finance.group_equipment",
                &[
                    "stats.spent_weapons",
                    "stats.spent_weapon_mods",
                    "stats.spent_ammo",
                    "stats.spent_armor",
                    "stats.spent_explosives",
                    "stats.spent_melee_weapons",
                    "stats.spent_parachutes",
                ],
            ),
            (
                "stats.finance.group_appearance",
                &[
                    "stats.spent_clothing",
                    "stats.spent_hair",
                    "stats.spent_tattoos",
                    "stats.spent_nails",
                    "stats.spent_piercings",
                    "stats.spent_makeup",
                    "stats.spent_grill",
                ],
            ),
            (
                "stats.finance.group_services",
                &[
                    "stats.spent_tickets",
                    "stats.spent_tolls",
                    "stats.spent_taxis",
                    "stats.spent_rydeme",
                    "stats.spent_transport",
                    "stats.spent_tips",
                    "stats.spent_hotel_tips",
                    "stats.spent_waitstaff",
                ],
            ),
            (
                "stats.finance.group_shops",
                &[
                    "stats.spent_drinks",
                    "stats.spent_food",
                    "stats.spent_alcohol",
                    "stats.spent_fast_food",
                    "stats.spent_room_service",
                    "stats.spent_snacks",
                    "stats.spent_zombix",
                ],
            ),
            (
                "stats.finance.group_misc",
                &["stats.spent_activities", "stats.spent_misc"],
            ),
            (
                "stats.section.losses",
                &[
                    "stats.lost_arrests",
                    "stats.lost_buckme",
                    "stats.lost_deaths",
                    "stats.lost_pocket_cash",
                    "stats.lost_stash_bag",
                    "stats.lost_character_stash_bag",
                ],
            ),
            ("stats.section.recovered", &["stats.recovered_stash_bag"]),
        ],
        Category::Combat => &[
            (
                "stats.section.combat",
                &[
                    "stats.kills_total",
                    "stats.headshots",
                    "stats.shots_fired",
                    "stats.stealth_takedowns",
                    "stats.time_stealth",
                    "stats.time_cover",
                ],
            ),
            (
                "stats.section.kills",
                &[
                    "stats.kills_enemies",
                    "stats.kills_civilians",
                    "stats.kills_law_total",
                    "stats.kills_law",
                    "stats.kills_military",
                    "stats.kills_noose",
                    "stats.kills_armed",
                    "stats.kills_animals",
                    "stats.kills_driveby",
                    "stats.kills_runover",
                    "stats.kills_vehicle_weapon",
                ],
            ),
            (
                "stats.section.incapacitations",
                &[
                    "stats.incapacitated_enemies",
                    "stats.incapacitated_civilians",
                    "stats.incapacitated_law_total",
                    "stats.incapacitated_law",
                    "stats.incapacitated_military",
                    "stats.incapacitated_noose",
                    "stats.incapacitated_armed",
                ],
            ),
            (
                "stats.section.recognition",
                &[
                    "stats.heat_areas",
                    "stats.time_heat_areas",
                    "stats.recognition_cleared",
                    "stats.recognition_partner",
                    "stats.recognition_appearance",
                    "stats.recognition_clothing",
                    "stats.recognition_vehicle",
                ],
            ),
            (
                "stats.section.crime",
                &[
                    "stats.crimes_reported",
                    "stats.cctv_destroyed",
                    "stats.holdups",
                    "stats.clean_robberies",
                    "stats.vaults_robbed",
                    "stats.vaults_unique",
                    "stats.safe_robberies",
                    "stats.lockboxes_robbed",
                    "stats.cash_registers_robbed",
                ],
            ),
            (
                "stats.section.deaths",
                &[
                    "stats.deaths",
                    "stats.deaths_while_wanted",
                    "stats.deaths_combat",
                    "stats.deaths_explosions",
                    "stats.deaths_falls",
                    "stats.deaths_fire",
                    "stats.deaths_traffic",
                    "stats.deaths_drowning",
                ],
            ),
            (
                "stats.section.police",
                &[
                    "stats.wanted_reached_any",
                    "stats.wanted_escapes_cops",
                    "stats.wanted_stars_gained",
                    "stats.wanted_evaded_any",
                    "stats.wanted_longest_duration",
                    "stats.wanted_longest_six_star",
                    "stats.wanted_evaded_land",
                    "stats.wanted_evaded_water",
                    "stats.wanted_evaded_air",
                    "stats.wanted_evaded_foot",
                    "stats.wanted_evaded_k9",
                    "stats.arrests",
                ],
            ),
        ],
        Category::Travel => &[
            (
                "stats.section.distance",
                &[
                    "stats.distance_total",
                    "stats.distance_vehicles",
                    "stats.distance_foot",
                    "stats.distance_walking",
                    "stats.distance_running",
                    "stats.distance_land",
                    "stats.distance_air",
                    "stats.distance_water",
                    "stats.distance_swimming",
                    "stats.distance_underwater",
                    "stats.distance_parachute",
                ],
            ),
            (
                "stats.section.travel_time",
                &[
                    "stats.time_on_foot",
                    "stats.time_in_vehicles",
                    "stats.time_walking",
                    "stats.time_jogging",
                    "stats.time_running",
                    "stats.time_sprinting",
                    "stats.time_swimming",
                    "stats.time_underwater",
                    "stats.time_aircraft",
                    "stats.time_watercraft",
                    "stats.time_parachute",
                ],
            ),
            (
                "stats.section.thefts",
                &[
                    "stats.stolen_vehicles",
                    "stats.stolen_cop_vehicles",
                    "stats.stolen_cars",
                    "stats.stolen_motorcycles",
                    "stats.stolen_bicycles",
                    "stats.stolen_atvs",
                    "stats.stolen_watercraft",
                    "stats.stolen_helicopters",
                    "stats.stolen_planes",
                    "stats.stolen_by_duplicate_key",
                    "stats.stolen_by_slimjim",
                    "stats.stolen_by_window",
                    "stats.vehicles_hotwired",
                ],
            ),
            (
                "stats.section.transport",
                &[
                    "stats.taxi_rides",
                    "stats.rydeme_rides",
                    "stats.public_transport_rides",
                    "stats.vehicles_rented",
                ],
            ),
            (
                "stats.section.service",
                &[
                    "stats.garages_owned",
                    "stats.vehicles_registered",
                    "stats.vehicles_refueled",
                    "stats.vehicles_recharged",
                    "stats.vehicles_resprayed",
                    "stats.vehicles_impounded",
                    "stats.vehicles_owned_destroyed",
                    "stats.vehicles_repaired_after_destroyed",
                ],
            ),
            (
                "stats.section.damage",
                &[
                    "stats.vehicles_destroyed_land",
                    "stats.vehicles_destroyed_water",
                    "stats.vehicles_destroyed_air",
                ],
            ),
        ],
        Category::Activities => &[
            (
                "stats.section.sport",
                &[
                    "stats.workouts",
                    "stats.races_won",
                    "stats.race_medals",
                    "stats.shooting_medals",
                    "stats.pool_opponents",
                    "stats.minigolf",
                ],
            ),
            (
                "stats.section.stunts",
                &[
                    "stats.challenges",
                    "stats.stunts",
                    "stats.stunt_jumps",
                    "stats.base_jumps",
                    "stats.under_bridges",
                    "stats.knife_flights",
                    "stats.drone_routes",
                ],
            ),
            (
                "stats.section.fishing",
                &[
                    "stats.fish_caught",
                    "stats.fish_lost",
                    "stats.fish_species",
                    "stats.animals_sold",
                    "stats.hunting_species_sold",
                    "stats.hunting_earnings",
                ],
            ),
            (
                "stats.section.lifestyle",
                &[
                    "stats.meditations",
                    "stats.solo_meditations",
                    "stats.dancing",
                    "stats.armor_equipped",
                ],
            ),
            (
                "stats.section.consumables",
                &[
                    "stats.food_consumed",
                    "stats.drinks_consumed",
                    "stats.zombix_used",
                    "stats.adrenaline_used",
                    "stats.cigarettes",
                    "stats.cigars",
                    "stats.weed",
                    "stats.vapes",
                    "stats.alcohol_consumed",
                ],
            ),
        ],
        Category::Collections => &[
            (
                "stats.section.exploration",
                &[
                    "stats.map_regions_revealed",
                    "stats.map_named_regions_visited",
                    "stats.discoverables",
                    "stats.animals_photographed",
                    "stats.vehicles_studied",
                    "stats.weapons_studied",
                    "stats.animals_studied",
                ],
            ),
            (
                "stats.section.collections",
                &[
                    "stats.collectibles",
                    "stats.collectible_cards",
                    "stats.collectible_sets",
                    "stats.hoops_found",
                    "stats.standout_vehicles",
                    "stats.weapon_variants",
                    "stats.gym_memberships",
                ],
            ),
            (
                "stats.section.equipment",
                &[
                    "stats.binoculars",
                    "stats.flashlight",
                    "stats.headphones",
                    "stats.masks",
                    "stats.metal_detector",
                ],
            ),
        ],
        Category::Records => &[
            (
                "stats.section.favorites",
                &[
                    "stats.favorite_weapon",
                    "stats.favorite_exercise",
                    "stats.favorite_food",
                    "stats.favorite_drink",
                    "stats.favorite_alcoholic_drink",
                ],
            ),
            (
                "stats.section.vehicles",
                &[
                    "stats.favorite_vehicle",
                    "stats.favorite_land_vehicle",
                    "stats.favorite_watercraft",
                    "stats.favorite_aircraft",
                ],
            ),
            (
                "stats.section.places",
                &[
                    "stats.favorite_robbery",
                    "stats.favorite_gunshop",
                    "stats.favorite_modshop",
                    "stats.favorite_clothing_shop",
                    "stats.favorite_hairshop",
                    "stats.favorite_tattooshop",
                    "stats.favorite_takeaway",
                    "stats.favorite_bar",
                ],
            ),
            (
                "stats.section.personal_records",
                &["stats.fish_largest_species", "stats.highest_fall_survived"],
            ),
        ],
        _ => &[],
    }
}

const TABLE_KEYS: [&str; 3] = [
    "stats.wanted_evaded_level",
    "stats.wanted_failures_level",
    "stats.wanted_time_level",
];

pub(super) fn extent(model: &StatisticsModel, category: Category) -> f32 {
    layout(
        model,
        category,
        None,
        Lang::En,
        0.,
        0.,
        0.,
        0.,
        1.,
        0.0..0.0,
    )
}

// The same traversal measures keyboard/controller bounds and paints the viewport.
// Coordinates and row pitches stay in logical pixels until the draw call.
pub(super) fn layout(
    model: &StatisticsModel,
    category: Category,
    mut canvas: Option<&mut Canvas>,
    lang: Lang,
    x: f32,
    y: f32,
    w: f32,
    gap: f32,
    s: f32,
    viewport: std::ops::Range<f32>,
) -> f32 {
    let rows = &model.rows;
    if rows.is_empty() && model.finance_summary.is_empty() {
        return 0.;
    }
    let half = (w - gap) * 0.5;
    let mut offset = 0.;
    if category == Category::Finances {
        if let Some(c) = canvas.as_deref_mut() {
            draw_finance_summary(c, &model.finance_summary, x, y, w, gap, s, &viewport);
        }
        offset += model.finance_summary.len().div_ceil(3) as f32 * 67.;
        if let Some(note) = model.finance_overlap_note.as_deref() {
            if let Some(c) = canvas
                .as_deref_mut()
                .filter(|_| y + offset * s >= viewport.start)
            {
                c.text(
                    note,
                    x + 2. * s,
                    y + offset * s,
                    w - 4. * s,
                    20. * s,
                    fitted_font_size(note, w - 8. * s, 12. * s, 8. * s, 400),
                    400,
                    GREY,
                    Align::Left,
                );
            }
            offset += 25.;
        }
    }
    if category == Category::Travel {
        if let Some(c) = canvas.as_deref_mut().filter(|_| y >= viewport.start) {
            let note = stat_text(lang, "stats.travel.overlap_note");
            c.text(
                note,
                x + 2. * s,
                y,
                w - 4. * s,
                18. * s,
                fitted_font_size(note, w - 8. * s, 12. * s, 8. * s, 400),
                400,
                DIM,
                Align::Left,
            );
        }
        offset += 23.;
    }
    for &(title, keys) in groups(category) {
        let items = keys.iter().filter_map(|key| row_for(rows, key));
        let count = items.clone().count();
        let table =
            title == "stats.section.police" && rows.iter().any(|r| row_matches(r, &TABLE_KEYS));
        if count == 0 && !table {
            continue;
        }
        let pitch = match category {
            Category::Records => 46.,
            Category::Collections => 40.,
            Category::Activities if rows.len() < 12 => 67.,
            Category::Activities => 29.,
            _ => 31.,
        };
        if let Some(c) = canvas.as_deref_mut() {
            let top = y + offset * s;
            if top >= viewport.start && top + (23. + pitch) * s <= viewport.end {
                section_title(c, lang, title, x, top, w, s);
            }
            for (i, row) in items.enumerate() {
                let cy = top + (23. + (i / 2) as f32 * pitch) * s;
                if cy < viewport.start || cy + pitch * s > viewport.end {
                    continue;
                }
                let cx = x + (i % 2) as f32 * (half + gap);
                let width = if i % 2 == 0 && i + 1 == count {
                    w
                } else {
                    half
                };
                if category == Category::Activities && rows.len() < 12 {
                    draw_feature_card(c, &row.label, &row.value, cx, cy, width, 59. * s, s);
                } else if category == Category::Records {
                    c.rrect(cx, cy, width, 42. * s, 7. * s, CARD_TOP.a(0.8));
                    for (text, dy, size, weight, color) in [
                        (&row.label, 2., 11.5, 500, GREY),
                        (&row.value, 20., 15., 650, GOLD),
                    ] {
                        c.text(
                            text,
                            cx + 10. * s,
                            cy + dy * s,
                            width - 20. * s,
                            19. * s,
                            fitted_font_size(text, width - 22. * s, size * s, 8. * s, weight),
                            weight,
                            color,
                            Align::Left,
                        );
                    }
                } else if title == "stats.section.equipment" {
                    draw_equipment_row(c, lang, row, cx, cy, width, s);
                } else {
                    compact_stat_row(c, row, cx, cy, width, s);
                    if category == Category::Collections {
                        if let Some(fill) = row.bar {
                            draw_level_bar(
                                c,
                                cx + 8. * s,
                                cy + 29. * s,
                                width - 16. * s,
                                fill,
                                s,
                                None,
                            );
                        }
                    }
                }
            }
        }
        let heading = if category == Category::Activities {
            26.
        } else {
            29.
        };
        offset += heading + count.div_ceil(2) as f32 * pitch;
        if table {
            if let Some(c) = canvas.as_deref_mut() {
                draw_wanted_table(c, lang, rows, x, y + offset * s, w, s, &viewport);
            }
            offset += 27. + 6. * 28. + 10.;
        }
    }
    offset
}

#[cfg(test)]
pub(super) fn check_groups(lang: Lang, category: Category, rows: &[StatisticsRowView]) {
    let groups = groups(category);
    if groups.is_empty() {
        return;
    }
    for &(title, _) in groups {
        assert_ne!(stat_text(lang, title), "—", "{} {title}", lang.tag());
    }
    for row in rows {
        let matches = groups
            .iter()
            .flat_map(|(_, keys)| keys.iter())
            .filter(|&&key| key == row.key)
            .count();
        assert_eq!(
            matches + usize::from(TABLE_KEYS.contains(&row.key)),
            1,
            "{category:?}: {}",
            row.key
        );
    }
}
