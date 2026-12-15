//! Player-facing save statistics selected from the typed save table.
//!
//! This catalogue deliberately includes only named, meaningful save records. It is not a dump of
//! all save rows: opaque IDs and per-object noise remain available to diagnostics, not the overlay.
#[cfg(feature = "save-reader")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Owner {
    General = 0,
    Jason = 1,
    Lucia = 2,
    WithPartner = 3,
    WithPartnerFreeroam = 4,
}

impl Owner {
    pub const ALL: [Owner; 3] = [Owner::General, Owner::Jason, Owner::Lucia];

    pub fn from_hash(hash: u32) -> Option<Self> {
        match hash {
            0x5b5e_effe => Some(Self::General),
            0x2535_0e5c => Some(Self::Jason),
            0xb363_4b85 => Some(Self::Lucia),
            0xa305_bf01 => Some(Self::WithPartner),
            0x99b6_b6dc => Some(Self::WithPartnerFreeroam),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Category {
    Overview = 0,
    Development = 1,
    Finances = 2,
    Combat = 3,
    Travel = 4,
    Activities = 5,
    Collections = 6,
    Records = 7,
}

impl Category {
    pub const ALL: [Self; 8] = [
        Self::Overview,
        Self::Development,
        Self::Finances,
        Self::Combat,
        Self::Travel,
        Self::Activities,
        Self::Collections,
        Self::Records,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Overview => "stats.category.overview",
            Self::Development => "stats.category.development",
            Self::Finances => "stats.category.finances",
            Self::Combat => "stats.category.combat",
            Self::Travel => "stats.category.travel",
            Self::Activities => "stats.category.activities",
            Self::Collections => "stats.category.collections",
            Self::Records => "stats.category.records",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Count,
    Dollars,
    Milliseconds,
    Metres,
    Percent,
    Flag,
    Score,
    Ratio,
    Text,
}

#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub key: &'static str,
    pub category: Category,
    pub base: &'static str,
    pub qualifier: &'static str,
    /// Bit mask: General=1, Jason=2, Lucia=4, withPartner=8, withPartnerFreeroam=16.
    pub owners: u8,
    pub unit: Unit,
}

const G: u8 = 1;
const J: u8 = 2;
const L: u8 = 4;
const ALL: u8 = G | J | L;
const PARTNER: u8 = 8;
const PARTNER_FREEROAM: u8 = 16;
const fn d(
    key: &'static str,
    category: Category,
    base: &'static str,
    qualifier: &'static str,
    owners: u8,
    unit: Unit,
) -> Definition {
    Definition {
        key,
        category,
        base,
        qualifier,
        owners,
        unit,
    }
}

/// Audited, human-readable subset of the 571-row catalogue. Entries are exact hash tuples at
/// runtime; absent rows are omitted. `sidetaskscompleted` and `numcollected.allsets` intentionally
/// are not checklist sources. `allsets` is shown as a general collection record only.
pub const DEFINITIONS: &[Definition] = &[
    d(
        "stats.play_time",
        Category::Overview,
        "totalplayingtimems",
        "",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.total_earned",
        Category::Overview,
        "lifetimemoneyearned",
        "",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_vehicle_sales",
        Category::Finances,
        "lifetimemoneyearned",
        "soldvehicles",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_jewelry_sales",
        Category::Finances,
        "lifetimemoneyearned",
        "soldjewelry",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_drug_sales",
        Category::Finances,
        "lifetimemoneyearned",
        "solddrugs",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_collectible_sales",
        Category::Finances,
        "lifetimemoneyearned",
        "soldcollectibles",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_interest",
        Category::Finances,
        "lifetimemoneyearned",
        "interest",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_looting",
        Category::Finances,
        "lifetimemoneyearned",
        "lootedpeds",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.savings_deposits",
        Category::Finances,
        "lifetimemoneyearned",
        "investment",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_marked_bills",
        Category::Finances,
        "lifetimemoneyearned",
        "soldcash",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.distance_total",
        Category::Overview,
        "dist",
        "travelled",
        G,
        Unit::Metres,
    ),
    d(
        "stats.kills_total",
        Category::Overview,
        "kills",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.bank_balance",
        Category::Finances,
        "moneyownednowbank",
        "",
        J | L,
        Unit::Dollars,
    ),
    d(
        "stats.total_funds",
        Category::Finances,
        "moneyownednow",
        "",
        J | L,
        Unit::Dollars,
    ),
    d(
        "stats.pocket_money",
        Category::Finances,
        "moneyownednowpocket",
        "",
        J | L,
        Unit::Dollars,
    ),
    d(
        "stats.earned_tasks",
        Category::Finances,
        "lifetimemoneyearned",
        "tasks",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_robberies",
        Category::Finances,
        "lifetimemoneyearned",
        "robberies",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_safe",
        Category::Finances,
        "lifetimemoneyearned",
        "safe",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_tills",
        Category::Finances,
        "lifetimemoneyearned",
        "till",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.earned_pickups",
        Category::Finances,
        "lifetimemoneyearned",
        "pickups",
        ALL,
        Unit::Dollars,
    ),
    d(
        "stats.spent_garages",
        Category::Finances,
        "lifetimemoneyspent",
        "properties",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_vehicle_mods",
        Category::Finances,
        "lifetimemoneyspent",
        "vehiclemods",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_weapons",
        Category::Finances,
        "lifetimemoneyspent",
        "weapons",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_clothing",
        Category::Finances,
        "lifetimemoneyspent",
        "clothes",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_food",
        Category::Finances,
        "lifetimemoneyspent",
        "food",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_drinks",
        Category::Finances,
        "lifetimemoneyspent",
        "drink",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_tattoos",
        Category::Finances,
        "lifetimemoneyspent",
        "tattoos",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_hair",
        Category::Finances,
        "lifetimemoneyspent",
        "hair",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_tickets",
        Category::Finances,
        "lifetimemoneyspent",
        "tickets",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_repairs",
        Category::Finances,
        "lifetimemoneyspent",
        "vehiclerepairs",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_registration",
        Category::Finances,
        "lifetimemoneyspent",
        "vehicleregistration",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_fuel",
        Category::Finances,
        "lifetimemoneyspent",
        "vehiclerefuel",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_tips",
        Category::Finances,
        "lifetimemoneyspent",
        "tipping",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_tolls",
        Category::Finances,
        "lifetimemoneyspent",
        "tollbooth",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_taxis",
        Category::Finances,
        "lifetimemoneyspent",
        "taxis",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_nails",
        Category::Finances,
        "lifetimemoneyspent",
        "nails",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_ammo",
        Category::Finances,
        "lifetimemoneyspent",
        "ammo",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_zombix",
        Category::Finances,
        "lifetimemoneyspent",
        "zombix",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_transport",
        Category::Finances,
        "lifetimemoneyspent",
        "transport",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_piercings",
        Category::Finances,
        "lifetimemoneyspent",
        "piercings",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_hotel_tips",
        Category::Finances,
        "lifetimemoneyspent",
        "tippinghotel",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_makeup",
        Category::Finances,
        "lifetimemoneyspent",
        "makeup",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_rydeme",
        Category::Finances,
        "lifetimemoneyspent",
        "rydeme",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_parachutes",
        Category::Finances,
        "lifetimemoneyspent",
        "parachute",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_weapon_mods",
        Category::Finances,
        "lifetimemoneyspent",
        "weaponsmods",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_armor",
        Category::Finances,
        "lifetimemoneyspent",
        "armor",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_activities",
        Category::Finances,
        "lifetimemoneyspent",
        "activities",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_alcohol",
        Category::Finances,
        "lifetimemoneyspent",
        "alcohol",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_waitstaff",
        Category::Finances,
        "lifetimemoneyspent",
        "tippingwaiters",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_fast_food",
        Category::Finances,
        "lifetimemoneyspent",
        "fastfood",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_room_service",
        Category::Finances,
        "lifetimemoneyspent",
        "roomservice",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_explosives",
        Category::Finances,
        "lifetimemoneyspent",
        "explosives",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_melee_weapons",
        Category::Finances,
        "lifetimemoneyspent",
        "meleeweapon",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_vehicle_recovery",
        Category::Finances,
        "lifetimemoneyspent",
        "vehiclerecover",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_snacks",
        Category::Finances,
        "lifetimemoneyspent",
        "snacks",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_misc",
        Category::Finances,
        "lifetimemoneyspent",
        "misc",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.spent_grill",
        Category::Finances,
        "lifetimemoneyspent",
        "grill",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.lost_pocket_cash",
        Category::Finances,
        "lifetimemoneylost",
        "pocket",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.lost_buckme",
        Category::Finances,
        "lifetimemoneylost",
        "buckme",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.lost_arrests",
        Category::Finances,
        "lifetimemoneylost",
        "busted",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.lost_deaths",
        Category::Finances,
        "lifetimemoneylost",
        "wasted",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.lost_stash_bag",
        Category::Finances,
        "lifetimemoneylost",
        "stashbag",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.recovered_stash_bag",
        Category::Finances,
        "lifetimemoneyrecovered",
        "stashbag",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.lost_character_stash_bag",
        Category::Finances,
        "lifetimemoneylost",
        "stashbag",
        J | L,
        Unit::Dollars,
    ),
    d(
        "stats.kills_armed",
        Category::Combat,
        "kills",
        "armed",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_driveby",
        Category::Combat,
        "kills",
        "driveby",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_runover",
        Category::Combat,
        "kills",
        "runover",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_vehicle_weapon",
        Category::Combat,
        "kills",
        "vehicleweapon",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_civilians",
        Category::Combat,
        "kills",
        "civilian",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_law",
        Category::Combat,
        "kills",
        "cop",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_law_total",
        Category::Combat,
        "kills",
        "law",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_animals",
        Category::Combat,
        "kills",
        "animal",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.kills_enemies",
        Category::Combat,
        "kills",
        "enemy",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.headshots",
        Category::Combat,
        "headshots",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.shots_fired",
        Category::Combat,
        "numused",
        "ammo",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.zombix_used",
        Category::Activities,
        "numused",
        "zombix",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.adrenaline_used",
        Category::Activities,
        "numused",
        "adrenaline",
        G,
        Unit::Count,
    ),
    d(
        "stats.cigars",
        Category::Activities,
        "numused",
        "cigars",
        G,
        Unit::Count,
    ),
    d(
        "stats.weed",
        Category::Activities,
        "numused",
        "weed",
        G,
        Unit::Count,
    ),
    d(
        "stats.vapes",
        Category::Activities,
        "numused",
        "vape",
        G,
        Unit::Count,
    ),
    d(
        "stats.armor_equipped",
        Category::Activities,
        "numtimesused",
        "armor",
        G,
        Unit::Count,
    ),
    d(
        "stats.alcohol_consumed",
        Category::Activities,
        "numconsumed",
        "alcoholicdrink",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths",
        Category::Overview,
        "deaths",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.deaths_combat",
        Category::Combat,
        "deaths",
        "combat",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths_explosions",
        Category::Combat,
        "deaths",
        "explosion",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths_falls",
        Category::Combat,
        "deaths",
        "fall",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths_fire",
        Category::Combat,
        "deaths",
        "fire",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths_traffic",
        Category::Combat,
        "deaths",
        "runover",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths_drowning",
        Category::Combat,
        "deaths",
        "drown",
        G,
        Unit::Count,
    ),
    d(
        "stats.deaths_while_wanted",
        Category::Combat,
        "deaths",
        "whilewanted",
        G,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_law",
        Category::Combat,
        "incapacitations",
        "cop",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_law_total",
        Category::Combat,
        "incapacitations",
        "law",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_enemies",
        Category::Combat,
        "incapacitations",
        "enemy",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_civilians",
        Category::Combat,
        "incapacitations",
        "civilian",
        G,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_noose",
        Category::Combat,
        "incapacitations",
        "swat",
        G,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_military",
        Category::Combat,
        "incapacitations",
        "military",
        G,
        Unit::Count,
    ),
    d(
        "stats.incapacitated_armed",
        Category::Combat,
        "incapacitations",
        "armed",
        G,
        Unit::Count,
    ),
    d(
        "stats.kills_noose",
        Category::Combat,
        "kills",
        "swat",
        G,
        Unit::Count,
    ),
    d(
        "stats.kills_military",
        Category::Combat,
        "kills",
        "military",
        G,
        Unit::Count,
    ),
    d(
        "stats.recognition_cleared",
        Category::Combat,
        "recognitionlost",
        "all",
        G,
        Unit::Count,
    ),
    d(
        "stats.recognition_partner",
        Category::Combat,
        "recognitionlost",
        "partner",
        G,
        Unit::Count,
    ),
    d(
        "stats.recognition_appearance",
        Category::Combat,
        "recognitionlost",
        "appearance",
        G,
        Unit::Count,
    ),
    d(
        "stats.recognition_clothing",
        Category::Combat,
        "recognitionlost",
        "clothing",
        G,
        Unit::Count,
    ),
    d(
        "stats.recognition_vehicle",
        Category::Combat,
        "recognitionlost",
        "vehicle",
        G,
        Unit::Count,
    ),
    d(
        "stats.stealth_takedowns",
        Category::Combat,
        "incapacitations",
        "stealthmeleeortakedown",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.wanted_reached_any",
        Category::Combat,
        "reachedwantedlevel",
        "level1",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.wanted_evaded_any",
        Category::Combat,
        "evadedwantedlevel",
        "any",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.wanted_stars_gained",
        Category::Combat,
        "reachedwantedlevel",
        "any",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.wanted_escapes_cops",
        Category::Combat,
        "wantedlevel_evasion_method",
        "law",
        G,
        Unit::Count,
    ),
    d(
        "stats.wanted_longest_duration",
        Category::Combat,
        "longesttimeinwantedlevel",
        "any",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.wanted_longest_six_star",
        Category::Combat,
        "longesttimeinwantedlevel",
        "level6",
        G,
        Unit::Milliseconds,
    ),
    d(
        "stats.wanted_evaded_k9",
        Category::Combat,
        "wantedlevel_evasion_method",
        "lawk9policeunit",
        G,
        Unit::Count,
    ),
    d(
        "stats.wanted_evaded_land",
        Category::Combat,
        "wantedlevel_evasion_method",
        "landcraft",
        G,
        Unit::Count,
    ),
    d(
        "stats.wanted_evaded_water",
        Category::Combat,
        "wantedlevel_evasion_method",
        "watercraft",
        G,
        Unit::Count,
    ),
    d(
        "stats.wanted_evaded_air",
        Category::Combat,
        "wantedlevel_evasion_method",
        "aircraft",
        G,
        Unit::Count,
    ),
    d(
        "stats.wanted_evaded_foot",
        Category::Combat,
        "wantedlevel_evasion_method",
        "onfoot",
        G,
        Unit::Count,
    ),
    d(
        "stats.crimes_reported",
        Category::Combat,
        "crimesreported",
        "totalreported",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.arrests",
        Category::Combat,
        "busted",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.holdups",
        Category::Combat,
        "holdups",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.clean_robberies",
        Category::Combat,
        "robbed",
        "clean",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.cctv_destroyed",
        Category::Combat,
        "destroyed",
        "cctv",
        G,
        Unit::Count,
    ),
    d(
        "stats.lockboxes_robbed",
        Category::Combat,
        "robbedlockboxes",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.cash_registers_robbed",
        Category::Combat,
        "robbedtills",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.vaults_robbed",
        Category::Combat,
        "robbedvaults",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.safe_robberies",
        Category::Combat,
        "robbedsafes",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.heat_areas",
        Category::Combat,
        "heatcleared",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.time_heat_areas",
        Category::Combat,
        "lifetimeheatareaduration",
        "",
        G,
        Unit::Milliseconds,
    ),
    d(
        "stats.animals_sold",
        Category::Activities,
        "huntinganimalssold",
        "animal",
        G,
        Unit::Count,
    ),
    d(
        "stats.hunting_species_sold",
        Category::Activities,
        "uniquehuntinganimalssold",
        "animal",
        G,
        Unit::Count,
    ),
    d(
        "stats.hunting_earnings",
        Category::Activities,
        "huntingcashcollected",
        "animal",
        G,
        Unit::Dollars,
    ),
    d(
        "stats.distance_foot",
        Category::Travel,
        "dist",
        "travelledfoot",
        ALL,
        Unit::Metres,
    ),
    d(
        "stats.distance_vehicles",
        Category::Travel,
        "dist",
        "invehicle",
        ALL,
        Unit::Metres,
    ),
    d(
        "stats.distance_land",
        Category::Travel,
        "dist",
        "landcraft",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_air",
        Category::Travel,
        "dist",
        "aircraft",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_water",
        Category::Travel,
        "dist",
        "watercraft",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_walking",
        Category::Travel,
        "dist",
        "walking",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_running",
        Category::Travel,
        "dist",
        "running",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_swimming",
        Category::Travel,
        "dist",
        "swimming",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_underwater",
        Category::Travel,
        "dist",
        "underwater",
        G,
        Unit::Metres,
    ),
    d(
        "stats.distance_parachute",
        Category::Travel,
        "dist",
        "parachute",
        G,
        Unit::Metres,
    ),
    d(
        "stats.time_on_foot",
        Category::Travel,
        "time",
        "travelledfoot",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_in_vehicles",
        Category::Travel,
        "time",
        "invehicle",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_walking",
        Category::Travel,
        "time",
        "walking",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_jogging",
        Category::Travel,
        "time",
        "jogging",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_running",
        Category::Travel,
        "time",
        "running",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_sprinting",
        Category::Travel,
        "time",
        "sprinting",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_swimming",
        Category::Travel,
        "time",
        "swimming",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_underwater",
        Category::Travel,
        "time",
        "underwater",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_aircraft",
        Category::Travel,
        "time",
        "aircraft",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_watercraft",
        Category::Travel,
        "time",
        "watercraft",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_stealth",
        Category::Combat,
        "time",
        "stealth",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_cover",
        Category::Combat,
        "time",
        "cover",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.time_parachute",
        Category::Travel,
        "time",
        "parachute",
        ALL,
        Unit::Milliseconds,
    ),
    d(
        "stats.stolen_vehicles",
        Category::Travel,
        "stolen",
        "vehicle",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.stolen_cars",
        Category::Travel,
        "stolenvehicletype",
        "car",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_motorcycles",
        Category::Travel,
        "stolenvehicletype",
        "bike",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_bicycles",
        Category::Travel,
        "stolenvehicletype",
        "bicycle",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_atvs",
        Category::Travel,
        "stolenvehicletype",
        "quadbike",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_watercraft",
        Category::Travel,
        "stolenvehicletype",
        "boat",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_helicopters",
        Category::Travel,
        "stolenvehicletype",
        "heli",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_planes",
        Category::Travel,
        "stolenvehicletype",
        "plane",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_cop_vehicles",
        Category::Travel,
        "stolen",
        "copveh",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_by_duplicate_key",
        Category::Travel,
        "stolenvehiclesbymethod",
        "clonekey",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_hotwired",
        Category::Travel,
        "hotwired",
        "vehicle",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_impounded",
        Category::Travel,
        "vehiclesimpounded",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_resprayed",
        Category::Travel,
        "paynsprayed",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_destroyed_land",
        Category::Travel,
        "destroyed",
        "landcraft",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_destroyed_water",
        Category::Travel,
        "destroyed",
        "watercraft",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_destroyed_air",
        Category::Travel,
        "destroyed",
        "aircraft",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_owned_destroyed",
        Category::Travel,
        "owneddestroyed",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_repaired_after_destroyed",
        Category::Travel,
        "destroyedvehiclesrepaired",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_registered",
        Category::Travel,
        "numpurchased",
        "vehicleregistration",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_refueled",
        Category::Travel,
        "numpurchased",
        "vehiclerefuel",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_recharged",
        Category::Travel,
        "numpurchased",
        "vehiclerecharge",
        G,
        Unit::Count,
    ),
    d(
        "stats.taxi_rides",
        Category::Travel,
        "numpurchased",
        "taxis",
        G,
        Unit::Count,
    ),
    d(
        "stats.rydeme_rides",
        Category::Travel,
        "numpurchased",
        "rydeme",
        G,
        Unit::Count,
    ),
    d(
        "stats.public_transport_rides",
        Category::Travel,
        "numpurchased",
        "transport",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_rented",
        Category::Travel,
        "numpurchased",
        "rentals",
        G,
        Unit::Count,
    ),
    d(
        "stats.garages_owned",
        Category::Travel,
        "propertiesowned",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.stolen_by_slimjim",
        Category::Travel,
        "stolenvehiclesbymethod",
        "slimjim",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.stolen_by_window",
        Category::Travel,
        "stolenvehiclesbymethod",
        "smashedwindow",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.workouts",
        Category::Activities,
        "numworkoutscompleted",
        "",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.partner_play_time",
        Category::Activities,
        "totalplayingtimems",
        "",
        PARTNER_FREEROAM,
        Unit::Milliseconds,
    ),
    d(
        "stats.partner_handholding",
        Category::Activities,
        "totalplayingtimems",
        "partnerhandholding",
        G,
        Unit::Milliseconds,
    ),
    d(
        "stats.partner_robberies",
        Category::Activities,
        "robbed",
        "shop",
        PARTNER,
        Unit::Count,
    ),
    d(
        "stats.partner_gang_operations",
        Category::Activities,
        "successfulhits",
        "allgangs",
        PARTNER,
        Unit::Count,
    ),
    d(
        "stats.meditations",
        Category::Activities,
        "uniquemeditations",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.solo_meditations",
        Category::Activities,
        "totalmeditations",
        "",
        J | L,
        Unit::Count,
    ),
    d(
        "stats.races_won",
        Category::Activities,
        "uniqueraceswon",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.race_medals",
        Category::Activities,
        "numgoldmedals",
        "racechallenges",
        G,
        Unit::Count,
    ),
    d(
        "stats.stunts",
        Category::Activities,
        "uniquestuntscompleted",
        "totalstunts",
        G,
        Unit::Count,
    ),
    d(
        "stats.stunt_jumps",
        Category::Activities,
        "uniquestuntscompleted",
        "stuntjumps",
        G,
        Unit::Count,
    ),
    d(
        "stats.base_jumps",
        Category::Activities,
        "stuntscompleted",
        "basejumps",
        G,
        Unit::Count,
    ),
    d(
        "stats.knife_flights",
        Category::Activities,
        "stuntscompleted",
        "knifeflights",
        G,
        Unit::Count,
    ),
    d(
        "stats.under_bridges",
        Category::Activities,
        "stuntscompleted",
        "underthebridge",
        G,
        Unit::Count,
    ),
    d(
        "stats.challenges",
        Category::Activities,
        "challengescompleted",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.discoverables",
        Category::Collections,
        "discoverablesfound",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.shooting_medals",
        Category::Activities,
        "shootingrangegoldmedals",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.pool_opponents",
        Category::Activities,
        "opponentsdefeated",
        "pool",
        G,
        Unit::Count,
    ),
    d(
        "stats.minigolf",
        Category::Activities,
        "golfcoursescompleted",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.drone_routes",
        Category::Activities,
        "droneracesroutescompleted",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.fish_caught",
        Category::Activities,
        "totalcaught",
        "fish",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.fish_species",
        Category::Activities,
        "uniquecaught",
        "fish",
        G,
        Unit::Count,
    ),
    d(
        "stats.fish_lost",
        Category::Activities,
        "totallost",
        "fish",
        G,
        Unit::Count,
    ),
    d(
        "stats.fish_largest_species",
        Category::Records,
        "biggestcaughtid",
        "fish",
        G,
        Unit::Text,
    ),
    d(
        "stats.highest_fall_survived",
        Category::Records,
        "longestsurvivedfreefall",
        "",
        G,
        Unit::Metres,
    ),
    d(
        "stats.favorite_weapon",
        Category::Records,
        "favoriteid",
        "weapon",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_vehicle",
        Category::Records,
        "favoriteid",
        "vehicle",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_land_vehicle",
        Category::Records,
        "favoriteid",
        "landcraft",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_aircraft",
        Category::Records,
        "favoriteid",
        "aircraft",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_watercraft",
        Category::Records,
        "favoriteid",
        "watercraft",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_exercise",
        Category::Records,
        "favoriteid",
        "exercise",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_food",
        Category::Records,
        "favoriteid",
        "food",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_drink",
        Category::Records,
        "favoriteid",
        "drink",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_alcoholic_drink",
        Category::Records,
        "favoriteid",
        "alcoholicdrink",
        ALL,
        Unit::Text,
    ),
    d(
        "stats.favorite_robbery",
        Category::Records,
        "favoriteid",
        "robbery",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_gunshop",
        Category::Records,
        "favoriteid",
        "gunshop",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_modshop",
        Category::Records,
        "favoriteid",
        "modshop",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_clothing_shop",
        Category::Records,
        "favoriteid",
        "clothingshop",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_hairshop",
        Category::Records,
        "favoriteid",
        "hairshop",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_tattooshop",
        Category::Records,
        "favoriteid",
        "tattooshop",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_takeaway",
        Category::Records,
        "favoriteid",
        "cafe",
        G,
        Unit::Text,
    ),
    d(
        "stats.favorite_bar",
        Category::Records,
        "favoriteid",
        "bar",
        G,
        Unit::Text,
    ),
    d(
        "stats.animals_photographed",
        Category::Collections,
        "photographed",
        "animal",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.food_consumed",
        Category::Activities,
        "numconsumed",
        "food",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.drinks_consumed",
        Category::Activities,
        "numconsumed",
        "drink",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.cigarettes",
        Category::Activities,
        "numused",
        "cigarettes",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.collectibles",
        Category::Collections,
        "numcollected",
        "collectibles",
        G,
        Unit::Count,
    ),
    d(
        "stats.hoops_found",
        Category::Collections,
        "hoopscored",
        "basketballhoopalllocations",
        G,
        Unit::Ratio,
    ),
    d(
        "stats.collectible_cards",
        Category::Collections,
        "numcollected",
        "collectiblecards",
        G,
        Unit::Count,
    ),
    d(
        "stats.collectible_sets",
        Category::Collections,
        "numcollected",
        "collectiblesetscompleted",
        G,
        Unit::Count,
    ),
    d(
        "stats.standout_vehicles",
        Category::Collections,
        "kitscollected",
        "vehicle",
        G,
        Unit::Ratio,
    ),
    d(
        "stats.weapon_variants",
        Category::Collections,
        "kitscollected",
        "weapon",
        G,
        Unit::Ratio,
    ),
    d(
        "stats.gym_memberships",
        Category::Collections,
        "gymmembershipowned",
        "",
        G,
        Unit::Ratio,
    ),
    d(
        "stats.vaults_unique",
        Category::Combat,
        "robbedvaultsunique",
        "",
        G,
        Unit::Count,
    ),
    d(
        "stats.vehicles_studied",
        Category::Collections,
        "studied",
        "vehicles",
        G,
        Unit::Count,
    ),
    d(
        "stats.weapons_studied",
        Category::Collections,
        "studied",
        "weapons",
        G,
        Unit::Count,
    ),
    d(
        "stats.animals_studied",
        Category::Collections,
        "studied",
        "animals",
        G,
        Unit::Count,
    ),
    d(
        "stats.metal_detector",
        Category::Collections,
        "acquired",
        "metaldetector",
        ALL,
        Unit::Flag,
    ),
    d(
        "stats.binoculars",
        Category::Collections,
        "acquired",
        "binoculars",
        ALL,
        Unit::Flag,
    ),
    d(
        "stats.flashlight",
        Category::Collections,
        "acquired",
        "flashlight",
        ALL,
        Unit::Flag,
    ),
    d(
        "stats.masks",
        Category::Collections,
        "acquired",
        "masks",
        ALL,
        Unit::Flag,
    ),
    d(
        "stats.headphones",
        Category::Collections,
        "acquired",
        "headphones",
        ALL,
        Unit::Flag,
    ),
    d(
        "stats.overpowers_health",
        Category::Development,
        "buffs",
        "health",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.overpowers_stamina",
        Category::Development,
        "buffs",
        "stamina",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.overpowers_focus",
        Category::Development,
        "buffs",
        "focus",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.buffs_health",
        Category::Development,
        "overpowers",
        "health",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.buffs_stamina",
        Category::Development,
        "overpowers",
        "stamina",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.buffs_focus",
        Category::Development,
        "overpowers",
        "focus",
        ALL,
        Unit::Count,
    ),
    d(
        "stats.dancing",
        Category::Activities,
        "time",
        "dancing",
        ALL,
        Unit::Milliseconds,
    ),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub key: &'static str,
    pub category: Category,
    pub owner: Owner,
    pub value_type: &'static str,
    pub exact: String,
    pub unit: Unit,
    pub item_index: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCounter {
    pub qualifier: u32,
    pub value_type: &'static str,
    pub exact: String,
    pub unit: Unit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub slot: String,
    pub title: String,
    pub source: String,
    pub saved_at_unix: u64,
    /// Progress fraction from the ASAV header. It matches the story-progress stat, not
    /// the game's overall completion percentage.
    pub story_progress_percent: f32,
    /// Overall completion from totalprogressmade / no qualifier / story000, when present.
    pub overall_completion_percent: Option<f32>,
    pub stale: bool,
    pub generation: u64,
    /// The save reader cannot establish which slot is active in the running game.
    pub active_slot_confirmed: bool,
    pub values: Vec<Value>,
    pub completion_counters: Vec<CompletionCounter>,
}

#[cfg(feature = "save-reader")]
const CHECK_COUNTERS: &[(u32, u32, u32, u32, Unit)] = &[
    // checklist qualifier, value base, value qualifier, value owner, display unit
    (
        0xff8e_60ab,
        0x8520_9c63,
        0xff8e_60ab,
        0x5b5e_effe,
        Unit::Count,
    ),
    (
        0x394a_10cc,
        0x8520_9c63,
        0x394a_10cc,
        0x5b5e_effe,
        Unit::Count,
    ),
    (
        0x03db_1ca3,
        0x8520_9c63,
        0x03db_1ca3,
        0x5b5e_effe,
        Unit::Count,
    ),
    (
        0x9fd5_c77f,
        0x8520_9c63,
        0x9fd5_c77f,
        0x5b5e_effe,
        Unit::Count,
    ),
    (
        0x986f_9d9b,
        0xd518_8146,
        0x986f_9d9b,
        0x5b5e_effe,
        Unit::Dollars,
    ),
    (
        0x830d_57d1,
        0xd518_8146,
        0x830d_57d1,
        0x5b5e_effe,
        Unit::Dollars,
    ),
    (
        0xf210_0f6e,
        0xd518_8146,
        0xf210_0f6e,
        0x5b5e_effe,
        Unit::Dollars,
    ),
    (0x7aee_1fa5, 0x0690_7d0c, 0, 0x5b5e_effe, Unit::Count),
    (
        0x45d2_d4c4,
        0xd518_8146,
        0x45d2_d4c4,
        0x5b5e_effe,
        Unit::Dollars,
    ),
    (0xe07d_ddc2, 0xe07d_ddc2, 0, 0x5b5e_effe, Unit::Count),
    (0xd70b_b3fc, 0xd70b_b3fc, 0, 0x5b5e_effe, Unit::Count),
    (0x3568_f5fe, 0x3568_f5fe, 0, 0x5b5e_effe, Unit::Count),
    (
        0x5768_2bab,
        0x41f1_4d28,
        0x5768_2bab,
        0x5b5e_effe,
        Unit::Count,
    ),
    (
        0x0a1a_8fe7,
        0x44c9_b543,
        0x0a1a_8fe7,
        0x5b5e_effe,
        Unit::Count,
    ),
    (0xa1a4_b648, 0xa1a4_b648, 0, 0x5b5e_effe, Unit::Count),
    (
        0x7fda_f325,
        0x7afe_7032,
        0x2b12_592f,
        0x5b5e_effe,
        Unit::Count,
    ),
    (
        0xe759_c3f0,
        0x7afe_7032,
        0x75fa_4d0c,
        0x5b5e_effe,
        Unit::Count,
    ),
];

#[cfg(feature = "save-reader")]
fn name_indexes() -> &'static (
    std::collections::HashMap<&'static str, u32>,
    std::collections::HashMap<&'static str, u32>,
    std::collections::HashMap<u32, &'static str>,
    std::collections::HashMap<u32, &'static str>,
) {
    static INDEXES: OnceLock<(
        std::collections::HashMap<&'static str, u32>,
        std::collections::HashMap<&'static str, u32>,
        std::collections::HashMap<u32, &'static str>,
        std::collections::HashMap<u32, &'static str>,
    )> = OnceLock::new();
    INDEXES.get_or_init(|| {
        let mut bases: std::collections::HashMap<&'static str, u32> =
            crate::stats_hash_db_catalog::STAT_BASE_NAMES
                .iter()
                .map(|(hash, name, _)| (*name, *hash))
                .collect();
        let qualifiers: std::collections::HashMap<&'static str, u32> =
            crate::stats_hash_db_catalog::STAT_QUALIFIER_NAMES
                .iter()
                .map(|(hash, name, _)| (*name, *hash))
                .collect();
        let mut bases_by_hash: std::collections::HashMap<u32, &'static str> =
            crate::stats_hash_db_catalog::STAT_BASE_NAMES
                .iter()
                .map(|(hash, name, _)| (*hash, *name))
                .collect();
        let qualifiers_by_hash: std::collections::HashMap<u32, &'static str> =
            crate::stats_hash_db_catalog::STAT_QUALIFIER_NAMES
                .iter()
                .map(|(hash, name, _)| (*hash, *name))
                .collect();
        // Unnamed in Hash DB; verified against exact English game labels in the local save.
        for (name, hash) in [
            ("wantedlevel_evasion_method", 0xcc17_94f6),
            ("wantedlevel_failures", 0xecd8_759c),
            ("crimesreported", 0x8721_7f52),
        ] {
            bases.insert(name, hash);
            bases_by_hash.insert(hash, name);
        }
        (bases, qualifiers, bases_by_hash, qualifiers_by_hash)
    })
}

#[cfg(feature = "save-reader")]
pub(crate) fn base_type_matches(row: &crate::save_reader::StatRow) -> bool {
    match (row.base_hash, row.value_type) {
        (0xcc17_94f6, "u32") | (0xecd8_759c, "int32") | (0x8721_7f52, "int32") => return true,
        (0xcc17_94f6, _) | (0xecd8_759c, _) | (0x8721_7f52, _) => return false,
        _ => {}
    }
    let bit = match row.value_type {
        "bool" => 1 << 0,
        "u8" => 1 << 1,
        "int16" => 1 << 2,
        "int32" => 1 << 3,
        "u32" => 1 << 4,
        "int64" => 1 << 5,
        "float" => 1 << 6,
        _ => return false,
    };
    let entries = &crate::stats_hash_db_catalog::STAT_BASE_NAMES;
    let Ok(index) = entries.binary_search_by_key(&row.base_hash, |entry| entry.0) else {
        return false;
    };
    crate::stats_hash_db_catalog::STAT_BASE_TYPE_MASKS[index] & bit != 0
}

#[cfg(feature = "save-reader")]
fn confirmed_hash_game_label(hash: u32) -> Option<&'static str> {
    // Kerosene's 2026-12-14 weapon database supplies this confirmed model-hash name;
    // it is absent from the bundled Save Garage game-label table.
    if hash == 0xedda_1bf8 {
        return Some("Vom Feuer VF5C");
    }
    // Observed item hashes resolved through current Hash DB names and the installed English
    // PRD0 tables using vicerpf. Keep only the allowlisted values from this user's save.
    if let Some(label) = match hash {
        0x623f_0093 => Some("Avery Pawn"),
        0xf021_8820 => Some("Sub Sandwich"),
        0xf768_0b7a => Some("Apple"),
        0xe05b_994b => Some("Protein Shake"),
        0x2649_913b => Some("Tequila Shot"),
        0xe66a_67e8 => Some("Gin and Tonic"),
        0xf1e5_7a28 => Some("Bench Press"),
        0xe778_40dc => Some("Cycle"),
        0xb685_4c5f => Some("Island Dreams Boat Charters"),
        0xbdcb_784e => Some("Chuck's Tackle & Shot"),
        0x4d22_8969 => Some("The Rusty Anchor"),
        0xfab5_75e7 => Some("Coastal Auto Care"),
        0xf836_f261 => Some("Po' Co Po'Boys"),
        0x07d3_4097 => Some("The Inked Mermaid"),
        0xb9a6_2751 => Some("Pearl House Hair Salon"),
        _ => None,
    } {
        return Some(label);
    }
    let labels = &crate::stats_hash_db_catalog::STAT_QUALIFIER_GAME_LABELS;
    let index = labels.binary_search_by_key(&hash, |entry| entry.0).ok()?;
    let (_, label, confidence) = labels[index];
    (confidence == 4 && !label.is_empty()).then_some(label)
}

#[cfg(feature = "save-reader")]
impl Snapshot {
    pub(crate) fn from_save(
        save: &crate::save_reader::DecodedSave,
        source: &str,
        stale: bool,
        generation: u64,
    ) -> Self {
        use std::collections::HashMap;
        let (bases, qualifiers, bases_by_hash, qualifiers_by_hash) = name_indexes();
        let mut targets: HashMap<(u32, u32), Vec<&Definition>> =
            HashMap::with_capacity(DEFINITIONS.len());
        for definition in DEFINITIONS {
            let Some(&base) = bases.get(definition.base) else {
                continue;
            };
            let qualifier = if definition.qualifier.is_empty() {
                0
            } else {
                let Some(&qualifier) = qualifiers.get(definition.qualifier) else {
                    continue;
                };
                qualifier
            };
            targets
                .entry((base, qualifier))
                .or_default()
                .push(definition);
        }
        let mut values = Vec::with_capacity(256);
        for row in &save.rows {
            if !base_type_matches(row) {
                continue;
            }
            if let Some(definitions) = targets.get(&(row.base_hash, row.qualifier_hash)) {
                let owner = Owner::from_hash(row.owner_hash);
                let Some(owner) = owner else { continue };
                for definition in definitions {
                    let bit = match owner {
                        Owner::General => G,
                        Owner::Jason => J,
                        Owner::Lucia => L,
                        Owner::WithPartner => PARTNER,
                        Owner::WithPartnerFreeroam => PARTNER_FREEROAM,
                    };
                    if definition.owners & bit != 0 {
                        let exact = if let Some(total) = match definition.key {
                            "stats.hoops_found" => Some(100),
                            "stats.standout_vehicles" => Some(280),
                            "stats.weapon_variants" => Some(130),
                            "stats.gym_memberships" => Some(8),
                            _ => None,
                        } {
                            format!("{}/{total}", row.value_exact)
                        } else if definition.unit == Unit::Text {
                            let Some(label) = row
                                .value_exact
                                .parse::<u32>()
                                .ok()
                                .and_then(confirmed_hash_game_label)
                            else {
                                continue;
                            };
                            label.to_owned()
                        } else {
                            row.value_exact.clone()
                        };
                        values.push(Value {
                            key: definition.key,
                            category: definition.category,
                            owner,
                            value_type: if definition.unit == Unit::Text {
                                "label"
                            } else {
                                row.value_type
                            },
                            exact,
                            unit: definition.unit,
                            item_index: None,
                        });
                    }
                }
            }
            // Individual hoop scores are useful player-facing collection progress. Item indices
            // have stable community names, but are shown as localized ordinals rather than IDs.
            if row.owner_hash == 0x5b5e_effe && row.value_type == "bool" {
                let base_name = bases_by_hash.get(&row.base_hash).copied();
                if base_name == Some("hoopscored") {
                    if let Some(qualifier_name) =
                        qualifiers_by_hash.get(&row.qualifier_hash).copied()
                    {
                        if let Some(number) = qualifier_name
                            .strip_prefix("basketballhoop")
                            .and_then(|n| n.parse::<u16>().ok())
                            .filter(|n| *n < 100)
                        {
                            values.push(Value {
                                key: "stats.hoop_location",
                                category: Category::Collections,
                                owner: Owner::General,
                                value_type: row.value_type,
                                exact: row.value_exact.clone(),
                                unit: Unit::Flag,
                                item_index: Some(number + 1),
                            });
                        }
                    }
                }
            }
            let owner = Owner::from_hash(row.owner_hash);
            if let (Some(owner), Some(base), Some(qualifier)) = (
                owner,
                bases_by_hash.get(&row.base_hash),
                qualifiers_by_hash.get(&row.qualifier_hash),
            ) {
                let (key, unit) = match (*base, *qualifier) {
                    ("evadedwantedlevel", q) if q.starts_with("level") => {
                        ("stats.wanted_evaded_level", Unit::Count)
                    }
                    ("timeinwantedlevel", q) if q.starts_with("level") => {
                        ("stats.wanted_time_level", Unit::Milliseconds)
                    }
                    ("wantedlevel_failures", q) if q.starts_with("level") => {
                        ("stats.wanted_failures_level", Unit::Count)
                    }
                    _ => ("", Unit::Count),
                };
                if !key.is_empty() {
                    if let Some(level) = qualifier
                        .strip_prefix("level")
                        .and_then(|n| n.parse::<u16>().ok())
                        .filter(|n| (1..=6).contains(n))
                    {
                        values.push(Value {
                            key,
                            category: Category::Combat,
                            owner,
                            value_type: row.value_type,
                            exact: row.value_exact.clone(),
                            unit,
                            item_index: Some(level),
                        });
                    }
                }
            }
        }
        for character in &save.extensions.characters {
            let Some(owner) = Owner::from_hash(character.owner_hash) else {
                continue;
            };
            if let Some(value) = &character.criminal_profile {
                values.push(Value {
                    key: "stats.criminal_profile_score",
                    category: Category::Combat,
                    owner,
                    value_type: "float",
                    exact: value.clone(),
                    unit: Unit::Score,
                    item_index: None,
                });
            }
            if let Some(value) = &character.criminal_profile_level {
                values.push(Value {
                    key: "stats.criminal_profile_level",
                    category: Category::Combat,
                    owner,
                    value_type: "u32",
                    exact: value.clone(),
                    unit: Unit::Count,
                    item_index: None,
                });
            }
            if let Some(value) = &character.special_meter {
                values.push(Value {
                    key: "stats.special_meter",
                    category: Category::Development,
                    owner,
                    value_type: "int32",
                    exact: format!("{value}/100"),
                    unit: Unit::Ratio,
                    item_index: None,
                });
            }
            for (name, value, max) in &character.levels {
                let key = match name.as_str() {
                    "strength" => "stats.strength_level",
                    "cardio" => "stats.cardio_level",
                    "focus" => "stats.focus_level",
                    _ => continue,
                };
                values.push(Value {
                    key,
                    category: Category::Development,
                    owner,
                    value_type: "int32",
                    exact: format!("{value}/{max}"),
                    unit: Unit::Ratio,
                    item_index: None,
                });
            }
        }
        if let Some(relationship) = &save.extensions.relationship {
            values.push(Value {
                key: "stats.relationship",
                category: Category::Development,
                owner: Owner::General,
                value_type: "int32",
                exact: format!("{}/{}", relationship.value, relationship.cap),
                unit: Unit::Ratio,
                item_index: None,
            });
            values.push(Value {
                key: "stats.relationship.level",
                category: Category::Development,
                owner: Owner::General,
                value_type: "u32",
                exact: relationship.level.to_string(),
                unit: Unit::Count,
                item_index: None,
            });
            values.push(Value {
                key: "stats.relationship.range",
                category: Category::Development,
                owner: Owner::General,
                value_type: "text",
                exact: format!("{}-{}", relationship.lower_cap, relationship.cap),
                unit: Unit::Text,
                item_index: None,
            });
        }
        if let Some(map) = &save.extensions.map {
            values.push(Value {
                key: "stats.map_regions_revealed",
                category: Category::Collections,
                owner: Owner::General,
                value_type: "u16",
                exact: format!("{}/{}", map.regions, map.total),
                unit: Unit::Ratio,
                item_index: None,
            });
        }
        if let Some((visited, total)) = save.extensions.named_regions_visited {
            values.push(Value {
                key: "stats.map_named_regions_visited",
                category: Category::Collections,
                owner: Owner::General,
                value_type: "bool-count",
                exact: format!("{visited}/{total}"),
                unit: Unit::Ratio,
                item_index: None,
            });
        }
        let completion_counters = CHECK_COUNTERS
            .iter()
            .filter_map(|(check_qualifier, base, qualifier, owner, unit)| {
                save.rows
                    .iter()
                    .find(|row| {
                        row.base_hash == *base
                            && row.qualifier_hash == *qualifier
                            && row.owner_hash == *owner
                            && base_type_matches(row)
                    })
                    .map(|row| CompletionCounter {
                        qualifier: *check_qualifier,
                        value_type: row.value_type,
                        exact: row.value_exact.clone(),
                        unit: *unit,
                    })
            })
            .collect();
        values.sort_by_key(|value| {
            (
                value.category as u8,
                value.owner as u8,
                value.item_index.unwrap_or(0),
                value.key,
            )
        });
        let overall_completion_percent = save
            .rows
            .iter()
            .find(|row| {
                row.base_hash == 0xd352_6971
                    && row.qualifier_hash == 0
                    && row.owner_hash == 0x5b5e_effe
                    && row.value_type == "float"
            })
            .and_then(|row| row.value_exact.parse::<f32>().ok())
            .filter(|value| value.is_finite() && (0.0..=100.0).contains(value));
        Self {
            slot: save.header.slot.clone(),
            title: save.header.title.clone(),
            source: source.to_string(),
            saved_at_unix: save.header.saved_at_unix,
            story_progress_percent: save.header.percent,
            overall_completion_percent,
            stale,
            generation,
            active_slot_confirmed: false,
            values,
            completion_counters,
        }
    }
}

pub fn label(lang: crate::i18n::Lang, key: &str) -> &'static str {
    crate::i18n::extended_text(lang, key).unwrap_or("—")
}

pub fn format_exact(value: &str, unit: Unit, lang: crate::i18n::Lang) -> String {
    let separator = if matches!(
        lang,
        crate::i18n::Lang::En | crate::i18n::Lang::ZhCn | crate::i18n::Lang::ZhTw
    ) {
        ','
    } else {
        ' '
    };
    match unit {
        Unit::Milliseconds => value
            .parse::<u64>()
            .map(|ms| format_duration(ms, lang))
            .unwrap_or_else(|_| value.to_string()),
        Unit::Dollars | Unit::Count => value
            .parse::<i128>()
            .map(|n| grouped(n, separator))
            .unwrap_or_else(|_| value.to_string()),
        Unit::Metres => value
            .parse::<f64>()
            .map(|metres| format_distance(metres, lang, separator))
            .unwrap_or_else(|_| value.to_string()),
        Unit::Percent => value
            .parse::<f64>()
            .map(|n| {
                format!(
                    "{}{}",
                    decimal(n, separator, decimal_mark(lang)),
                    if matches!(lang, crate::i18n::Lang::En) {
                        "%"
                    } else {
                        " %"
                    }
                )
            })
            .unwrap_or_else(|_| value.to_string()),
        Unit::Score => value
            .parse::<f64>()
            .map(|n| decimal(n, separator, decimal_mark(lang)))
            .unwrap_or_else(|_| value.to_string()),
        Unit::Ratio => value
            .split_once('/')
            .map(|(current, total)| {
                let format_part = |part: &str| {
                    part.parse::<i128>()
                        .map(|n| grouped(n, separator))
                        .unwrap_or_else(|_| part.to_string())
                };
                format!("{} / {}", format_part(current), format_part(total))
            })
            .unwrap_or_else(|| value.to_string()),
        Unit::Text => value.to_string(),
        Unit::Flag => {
            let key = if value.eq_ignore_ascii_case("true") {
                "stats.yes"
            } else {
                "stats.no"
            };
            label(lang, key).to_string()
        }
    }
}

fn grouped(n: i128, separator: char) -> String {
    let raw = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(raw.len() + raw.len() / 3);
    if n < 0 {
        out.push('-');
    }
    for (index, ch) in raw.chars().enumerate() {
        if index > 0 && (raw.len() - index).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(ch);
    }
    out
}

fn decimal(n: f64, separator: char, decimal: char) -> String {
    let rounded = format!("{n:.1}");
    let (whole, fraction) = rounded.split_once('.').unwrap_or((&rounded, "0"));
    let whole = whole
        .parse::<i128>()
        .map(|n| grouped(n, separator))
        .unwrap_or_else(|_| whole.to_string());
    format!("{whole}{decimal}{fraction}")
}

fn format_distance(metres: f64, lang: crate::i18n::Lang, separator: char) -> String {
    let (value, unit) = if metres.abs() >= 1_000.0 {
        (metres / 1_000.0, "stats.unit.kilometer")
    } else {
        (metres, "stats.unit.meter")
    };
    let rounded = (value * 10.0).round() / 10.0;
    let number = if rounded.fract() == 0.0 {
        grouped(rounded as i128, separator)
    } else {
        decimal(rounded, separator, decimal_mark(lang))
    };
    format!("{number} {}", label(lang, unit))
}

fn decimal_mark(lang: crate::i18n::Lang) -> char {
    if matches!(
        lang,
        crate::i18n::Lang::En | crate::i18n::Lang::ZhCn | crate::i18n::Lang::ZhTw
    ) {
        '.'
    } else {
        ','
    }
}

fn format_duration(ms: u64, lang: crate::i18n::Lang) -> String {
    let seconds = ms / 1_000;
    let hours = seconds / 3_600;
    let minutes = (seconds / 60) % 60;
    let secs = seconds % 60;
    let terms = [
        (hours, "stats.duration_hour"),
        (minutes, "stats.duration_minute"),
        (secs, "stats.duration_second"),
    ];
    let mut parts = terms
        .into_iter()
        .filter(|(count, _)| *count != 0)
        .map(|(count, key)| format!("{count} {}", label(lang, key)))
        .collect::<Vec<_>>();
    if parts.is_empty() {
        parts.push(format!("0 {}", label(lang, "stats.duration_second")));
    }
    parts.join(" ")
}

#[cfg(all(test, feature = "save-reader"))]
mod tests {
    use super::*;
    use crate::save_reader::{DecodedSave, SaveHeader, StatRow};

    fn row(base: &str, qualifier: &str, owner: u32, kind: &'static str, value: &str) -> StatRow {
        let (bases, qualifiers, _, _) = name_indexes();
        row_hash(
            bases[base],
            if qualifier.is_empty() {
                0
            } else {
                qualifiers[qualifier]
            },
            owner,
            kind,
            value,
        )
    }

    fn row_hash(
        base_hash: u32,
        qualifier_hash: u32,
        owner: u32,
        kind: &'static str,
        value: &str,
    ) -> StatRow {
        StatRow {
            group_id: 1,
            value_type: kind,
            row_index: 0,
            base_index: 0,
            qualifier_index: 0,
            owner_index: 0,
            base_hash,
            qualifier_hash,
            owner_hash: owner,
            value_exact: value.into(),
            value_f32_bits: None,
        }
    }

    fn save(rows: Vec<StatRow>) -> DecodedSave {
        DecodedSave {
            header: SaveHeader {
                version: 2,
                slot: "SARC".into(),
                title: "Reference".into(),
                saved_at_unix: 1_765_152_000,
                percent: 41.8,
                end: 0,
                clear_size: 0,
                decoded_size: 0,
            },
            rows,
            group_count: 1,
            extensions: crate::save_reader::SaveExtensions::default(),
        }
    }

    #[test]
    fn keeps_int64_precision_and_character_owners_separate() {
        let general = row(
            "totalplayingtimems",
            "",
            0x5b5e_effe,
            "int64",
            "9007199254740993",
        );
        let jason = row("totalplayingtimems", "", 0x2535_0e5c, "int64", "153656285");
        let lucia = row("totalplayingtimems", "", 0xb363_4b85, "int64", "58966880");
        let model = Snapshot::from_save(&save(vec![general, jason, lucia]), "fixture", false, 1);
        assert_eq!(
            model
                .values
                .iter()
                .filter(|v| v.key == "stats.play_time")
                .count(),
            3
        );
        assert!(model
            .values
            .iter()
            .any(|v| v.owner == Owner::General && v.exact == "9007199254740993"));
        assert!(model
            .values
            .iter()
            .any(|v| v.owner == Owner::Jason && v.exact == "153656285"));
        assert!(model
            .values
            .iter()
            .any(|v| v.owner == Owner::Lucia && v.exact == "58966880"));
        assert!(!model.active_slot_confirmed);
    }

    #[test]
    fn separates_save_story_progress_from_overall_completion() {
        let mut decoded = save(vec![
            row("totalprogressmade", "", 0x5b5e_effe, "float", "41.982204"),
            row(
                "totalprogressmade",
                "story",
                0x5b5e_effe,
                "float",
                "53.460003",
            ),
        ]);
        decoded.header.percent = 53.4600029;
        let snapshot = Snapshot::from_save(&decoded, "fixture", false, 1);

        assert_eq!(snapshot.overall_completion_percent, Some(41.982204));
        assert!((snapshot.story_progress_percent - 53.4600029).abs() < 0.00001);
        let story_stat = decoded
            .rows
            .iter()
            .find(|row| row.qualifier_hash == name_indexes().1["story"])
            .unwrap();
        assert!(
            (story_stat.value_exact.parse::<f32>().unwrap() - snapshot.story_progress_percent)
                .abs()
                < 0.00001
        );
    }

    #[test]
    fn savings_deposits_and_marked_bill_proceeds_keep_their_distinct_meaning_for_all_owners() {
        let rows = [0x5b5e_effe, 0x2535_0e5c, 0xb363_4b85]
            .into_iter()
            .flat_map(|owner| {
                [
                    row("lifetimemoneyearned", "investment", owner, "int64", "98000"),
                    row("lifetimemoneyearned", "soldcash", owner, "int64", "41050"),
                ]
            })
            .collect();
        let snapshot = Snapshot::from_save(&save(rows), "fixture", false, 1);
        for owner in [Owner::General, Owner::Jason, Owner::Lucia] {
            assert!(snapshot.values.iter().any(|value| {
                value.key == "stats.savings_deposits"
                    && value.owner == owner
                    && value.category == Category::Finances
            }));
            assert!(snapshot.values.iter().any(|value| {
                value.key == "stats.earned_marked_bills"
                    && value.owner == owner
                    && value.category == Category::Finances
            }));
            assert!(!snapshot
                .values
                .iter()
                .any(|value| value.key == "stats.earned_deposits"));
        }
    }

    #[test]
    fn current_total_funds_is_a_distinct_owned_balance() {
        let rows = [0x2535_0e5c, 0xb363_4b85]
            .into_iter()
            .map(|owner| row("moneyownednow", "", owner, "int64", "74028"))
            .collect();
        let snapshot = Snapshot::from_save(&save(rows), "fixture", false, 1);
        assert_eq!(
            snapshot
                .values
                .iter()
                .filter(|value| value.key == "stats.total_funds")
                .count(),
            2
        );
        assert!(snapshot
            .values
            .iter()
            .all(|value| { value.key != "stats.total_funds" || value.unit == Unit::Dollars }));
    }

    #[test]
    fn wanted_statistics_keep_pursuits_stars_escapes_failures_and_times_distinct() {
        let rows = vec![
            row("reachedwantedlevel", "level1", 0x5b5e_effe, "int32", "184"),
            row("reachedwantedlevel", "any", 0x5b5e_effe, "int32", "362"),
            row("evadedwantedlevel", "any", 0x5b5e_effe, "int32", "321"),
            row("evadedwantedlevel", "level6", 0xb363_4b85, "int32", "1"),
            row_hash(0xecd8_759c, 0xe067_fc5a, 0x5b5e_effe, "int32", "0"),
            row_hash(0xcc17_94f6, 0x11ca_4541, 0x5b5e_effe, "u32", "84"),
            row(
                "timeinwantedlevel",
                "level6",
                0x5b5e_effe,
                "int64",
                "7200000",
            ),
        ];
        let snapshot = Snapshot::from_save(&save(rows), "fixture", false, 1);
        for (key, owner, exact) in [
            ("stats.wanted_reached_any", Owner::General, "184"),
            ("stats.wanted_stars_gained", Owner::General, "362"),
            ("stats.wanted_evaded_any", Owner::General, "321"),
            ("stats.wanted_escapes_cops", Owner::General, "84"),
            ("stats.wanted_evaded_level", Owner::Lucia, "1"),
            ("stats.wanted_failures_level", Owner::General, "0"),
        ] {
            assert!(snapshot
                .values
                .iter()
                .any(|value| { value.key == key && value.owner == owner && value.exact == exact }));
        }
        for (key, owner, exact, unit) in [(
            "stats.wanted_time_level",
            Owner::General,
            "7200000",
            Unit::Milliseconds,
        )] {
            assert!(snapshot.values.iter().any(|value| {
                value.key == key
                    && value.owner == owner
                    && value.item_index == Some(6)
                    && value.exact == exact
                    && value.unit == unit
            }));
        }
        assert!(!snapshot
            .values
            .iter()
            .any(|value| value.key == "stats.wanted_reached_level"));
    }

    #[test]
    fn reference_menu_counters_keep_their_exact_tuples_and_units() {
        let rows = vec![
            row("numused", "zombix", 0x5b5e_effe, "u32", "70"),
            row("numused", "adrenaline", 0x5b5e_effe, "u32", "29"),
            row("numused", "cigars", 0x5b5e_effe, "u32", "2"),
            row("numused", "weed", 0x5b5e_effe, "u32", "3"),
            row("numused", "vape", 0x5b5e_effe, "u32", "1"),
            row("numconsumed", "alcoholicdrink", 0x5b5e_effe, "int32", "25"),
            row(
                "longesttimeinwantedlevel",
                "level6",
                0x5b5e_effe,
                "int64",
                "0",
            ),
            row(
                "wantedlevel_evasion_method",
                "lawk9policeunit",
                0x5b5e_effe,
                "u32",
                "6",
            ),
            row(
                "wantedlevel_evasion_method",
                "landcraft",
                0x5b5e_effe,
                "u32",
                "99",
            ),
            row(
                "wantedlevel_evasion_method",
                "watercraft",
                0x5b5e_effe,
                "u32",
                "7",
            ),
            row(
                "wantedlevel_evasion_method",
                "aircraft",
                0x5b5e_effe,
                "u32",
                "2",
            ),
            row(
                "wantedlevel_evasion_method",
                "onfoot",
                0x5b5e_effe,
                "u32",
                "58",
            ),
            row(
                "lifetimeheatareaduration",
                "",
                0x5b5e_effe,
                "int64",
                "14964000",
            ),
            row("incapacitations", "armed", 0x5b5e_effe, "int32", "459"),
            row("deaths", "whilewanted", 0x5b5e_effe, "int32", "2"),
            row("huntinganimalssold", "animal", 0x5b5e_effe, "u32", "0"),
            row(
                "uniquehuntinganimalssold",
                "animal",
                0x5b5e_effe,
                "u32",
                "0",
            ),
            row("huntingcashcollected", "animal", 0x5b5e_effe, "int64", "0"),
            row("dist", "parachute", 0x5b5e_effe, "float", "1711.647827"),
            row(
                "longestsurvivedfreefall",
                "",
                0x5b5e_effe,
                "float",
                "18.665531",
            ),
        ];
        let snapshot = Snapshot::from_save(&save(rows), "fixture", false, 1);
        for (key, exact, unit) in [
            ("stats.zombix_used", "70", Unit::Count),
            ("stats.adrenaline_used", "29", Unit::Count),
            ("stats.cigars", "2", Unit::Count),
            ("stats.weed", "3", Unit::Count),
            ("stats.vapes", "1", Unit::Count),
            ("stats.alcohol_consumed", "25", Unit::Count),
            ("stats.wanted_longest_six_star", "0", Unit::Milliseconds),
            ("stats.wanted_evaded_k9", "6", Unit::Count),
            ("stats.wanted_evaded_land", "99", Unit::Count),
            ("stats.wanted_evaded_water", "7", Unit::Count),
            ("stats.wanted_evaded_air", "2", Unit::Count),
            ("stats.wanted_evaded_foot", "58", Unit::Count),
            ("stats.time_heat_areas", "14964000", Unit::Milliseconds),
            ("stats.incapacitated_armed", "459", Unit::Count),
            ("stats.deaths_while_wanted", "2", Unit::Count),
            ("stats.animals_sold", "0", Unit::Count),
            ("stats.hunting_species_sold", "0", Unit::Count),
            ("stats.hunting_earnings", "0", Unit::Dollars),
            ("stats.distance_parachute", "1711.647827", Unit::Metres),
            ("stats.highest_fall_survived", "18.665531", Unit::Metres),
        ] {
            assert!(
                snapshot.values.iter().any(|value| {
                    value.key == key && value.exact == exact && value.unit == unit
                }),
                "missing {key}={exact}"
            );
        }
    }

    #[test]
    fn resolves_fish_and_favourite_ids_only_through_confirmed_hash_labels() {
        assert_eq!(
            confirmed_hash_game_label(0xa241_d267),
            Some("Stoplight Parrotfish")
        );
        assert_eq!(confirmed_hash_game_label(0x362c_337e), Some("GIRARDI ES9"));
        assert_eq!(
            confirmed_hash_game_label(0xedda_1bf8),
            Some("Vom Feuer VF5C")
        );
        assert_eq!(confirmed_hash_game_label(0x0000_0001), None);
        let rows = vec![
            row("biggestcaughtid", "fish", 0x5b5e_effe, "u32", "2722222695"),
            row("biggestcaught", "fish", 0x5b5e_effe, "float", "2.608208"),
            row("favoriteid", "weapon", 0x2535_0e5c, "u32", "908866430"),
            row("favoriteid", "weapon", 0xb363_4b85, "u32", "3990494200"),
            row("favoriteid", "vehicle", 0x2535_0e5c, "u32", "1234567890"),
        ];
        let model = Snapshot::from_save(&save(rows), "fixture", false, 1);
        assert!(model.values.iter().any(|value| {
            value.key == "stats.fish_largest_species" && value.exact == "Stoplight Parrotfish"
        }));
        assert!(model
            .values
            .iter()
            .any(|value| { value.key == "stats.favorite_weapon" && value.exact == "GIRARDI ES9" }));
        assert!(model.values.iter().any(|value| {
            value.key == "stats.favorite_weapon"
                && value.owner == Owner::Lucia
                && value.exact == "Vom Feuer VF5C"
        }));
        assert!(!model
            .values
            .iter()
            .any(|value| value.key == "stats.favorite_vehicle"));
        assert!(!model
            .values
            .iter()
            .any(|value| value.key == "stats.fish_largest_measure"));
    }

    #[test]
    fn player_development_relation_and_map_are_projected_as_separate_sources() {
        let mut save = save(Vec::new());
        save.extensions
            .characters
            .push(crate::save_reader::CharacterExtension {
                owner_hash: 0xb363_4b85,
                criminal_profile: Some("-25".into()),
                criminal_profile_level: Some("0".into()),
                special_meter: Some("67".into()),
                levels: vec![("strength".into(), "4".into(), 4)],
            });
        save.extensions.relationship = Some(crate::save_reader::RelationshipExtension {
            value: 52,
            lower_cap: 22,
            cap: 69,
            level: 1,
            locked: false,
            disabled: false,
        });
        save.extensions.map = Some(crate::save_reader::MapProgress {
            regions: 512,
            named_regions: 38,
            cells: 474,
            total: 889,
        });
        save.extensions.named_regions_visited = Some((23, 52));
        let model = Snapshot::from_save(&save, "fixture", false, 1);
        for (key, owner, exact) in [
            ("stats.criminal_profile_score", Owner::Lucia, "-25"),
            ("stats.criminal_profile_level", Owner::Lucia, "0"),
            ("stats.strength_level", Owner::Lucia, "4/4"),
            ("stats.relationship", Owner::General, "52/69"),
            ("stats.relationship.level", Owner::General, "1"),
            ("stats.relationship.range", Owner::General, "22-69"),
            ("stats.map_regions_revealed", Owner::General, "512/889"),
            ("stats.map_named_regions_visited", Owner::General, "23/52"),
        ] {
            assert!(model
                .values
                .iter()
                .any(|value| value.key == key && value.owner == owner && value.exact == exact));
        }
        let break_level = model
            .values
            .iter()
            .find(|value| value.key == "stats.criminal_profile_level")
            .unwrap();
        assert_eq!(break_level.value_type, "u32");
        assert_eq!(break_level.unit, Unit::Count);
        assert!(model.values.iter().any(|value| {
            value.key == "stats.relationship" && value.category == Category::Development
        }));
        assert!(!model
            .values
            .iter()
            .any(|value| value.key == "stats.skill_slot"));
    }

    #[test]
    fn omits_values_whose_runtime_type_conflicts_with_hash_database() {
        let wrong_time = row("totalplayingtimems", "", 0x5b5e_effe, "float", "900.5");
        let wrong_distance = row("dist", "travelled", 0x5b5e_effe, "int64", "900");
        let model =
            Snapshot::from_save(&save(vec![wrong_time, wrong_distance]), "fixture", false, 1);
        assert!(model.values.is_empty());
    }

    #[test]
    fn only_explicit_safe_completion_counter_tuples_are_exposed() {
        let (_, base, qualifier, owner, _) = CHECK_COUNTERS[0];
        let exact_banks = row_hash(base, qualifier, owner, "u32", "24");
        let optional_tasks = row("sidetaskscompleted", "", 0x5b5e_effe, "int32", "109");
        let all_sets = row("numcollected", "allsets", 0x5b5e_effe, "u32", "15");
        let confirmed_sets = row(
            "numcollected",
            "collectiblesetscompleted",
            0x5b5e_effe,
            "u32",
            "8",
        );
        let model = Snapshot::from_save(
            &save(vec![exact_banks, optional_tasks, all_sets, confirmed_sets]),
            "fixture",
            false,
            1,
        );
        assert_eq!(model.completion_counters.len(), 1);
        assert_eq!(model.completion_counters[0].exact, "24");
        assert!(!model
            .completion_counters
            .iter()
            .any(|counter| counter.exact == "109" || counter.exact == "15"));
        assert!(model
            .values
            .iter()
            .any(|value| { value.key == "stats.collectible_sets" && value.exact == "8" }));
        assert!(!model
            .values
            .iter()
            .any(|value| { value.key == "stats.collectible_sets" && value.exact == "15" }));
    }

    #[test]
    fn basketball_hoop_aggregate_replaces_individual_collection_flags() {
        let aggregate = row(
            "hoopscored",
            "basketballhoopalllocations",
            0x5b5e_effe,
            "u32",
            "38",
        );
        let individual = row("hoopscored", "basketballhoop1", 0x5b5e_effe, "bool", "true");
        let snapshot = Snapshot::from_save(&save(vec![aggregate, individual]), "fixture", false, 1);
        let hoops = snapshot
            .values
            .iter()
            .find(|value| value.key == "stats.hoops_found")
            .expect("confirmed aggregate should be projected");
        assert_eq!(hoops.exact, "38/100");
        assert_eq!(hoops.unit, Unit::Ratio);
        assert!(snapshot
            .values
            .iter()
            .any(|value| value.key == "stats.hoop_location"));
    }

    #[test]
    fn official_collection_limits_are_separate_from_checklist_thresholds() {
        let snapshot = Snapshot::from_save(
            &save(vec![
                row("kitscollected", "vehicle", 0x5b5e_effe, "u8", "9"),
                row("kitscollected", "weapon", 0x5b5e_effe, "u8", "9"),
                row("gymmembershipowned", "", 0x5b5e_effe, "u8", "1"),
            ]),
            "fixture",
            false,
            1,
        );
        for (key, exact) in [
            ("stats.standout_vehicles", "9/280"),
            ("stats.weapon_variants", "9/130"),
            ("stats.gym_memberships", "1/8"),
        ] {
            let value = snapshot
                .values
                .iter()
                .find(|value| value.key == key)
                .unwrap();
            assert_eq!(value.exact, exact);
            assert_eq!(value.unit, Unit::Ratio);
        }
    }

    #[test]
    fn partner_statistics_retain_their_distinct_owner() {
        let snapshot = Snapshot::from_save(
            &save(vec![
                row("totalplayingtimems", "", 0x99b6_b6dc, "int64", "46803459"),
                row(
                    "totalplayingtimems",
                    "partnerhandholding",
                    0x5b5e_effe,
                    "int64",
                    "640557",
                ),
                row("robbed", "shop", 0xa305_bf01, "u32", "13"),
                row("successfulhits", "allgangs", 0xa305_bf01, "int32", "7"),
            ]),
            "fixture",
            false,
            1,
        );
        for (key, owner, exact) in [
            (
                "stats.partner_play_time",
                Owner::WithPartnerFreeroam,
                "46803459",
            ),
            ("stats.partner_handholding", Owner::General, "640557"),
            ("stats.partner_robberies", Owner::WithPartner, "13"),
            ("stats.partner_gang_operations", Owner::WithPartner, "7"),
        ] {
            assert!(snapshot
                .values
                .iter()
                .any(|value| { value.key == key && value.owner == owner && value.exact == exact }));
        }
    }

    #[test]
    fn police_rows_separate_cops_from_all_law_enforcement_totals() {
        let model = Snapshot::from_save(
            &save(vec![
                row("kills", "cop", 0x5b5e_effe, "int32", "32"),
                row("kills", "law", 0x5b5e_effe, "int32", "37"),
                row("incapacitations", "cop", 0x5b5e_effe, "int32", "49"),
                row("incapacitations", "law", 0x5b5e_effe, "int32", "56"),
                row("kills", "swat", 0x5b5e_effe, "int32", "0"),
                row("kills", "military", 0x5b5e_effe, "int32", "5"),
                row("incapacitations", "swat", 0x5b5e_effe, "int32", "1"),
                row("incapacitations", "military", 0x5b5e_effe, "int32", "6"),
            ]),
            "fixture",
            false,
            1,
        );
        for (key, value) in [
            ("stats.kills_law", "32"),
            ("stats.kills_law_total", "37"),
            ("stats.incapacitated_law", "49"),
            ("stats.incapacitated_law_total", "56"),
        ] {
            assert!(
                model
                    .values
                    .iter()
                    .any(|row| row.key == key && row.exact == value),
                "missing {key}={value}; rows: {:?}",
                model.values
            );
        }
        assert_eq!(32 + 0 + 5, 37);
        assert_eq!(49 + 1 + 6, 56);
    }

    #[test]
    fn attribute_increase_and_boost_labels_follow_reference_values() {
        let model = Snapshot::from_save(
            &save(vec![
                row("buffs", "health", 0x5b5e_effe, "int32", "71"),
                row("overpowers", "health", 0x5b5e_effe, "int32", "27"),
                row("buffs", "stamina", 0x5b5e_effe, "int32", "146"),
                row("overpowers", "stamina", 0x5b5e_effe, "int32", "27"),
                row("buffs", "focus", 0x5b5e_effe, "int32", "141"),
                row("overpowers", "focus", 0x5b5e_effe, "int32", "28"),
                row(
                    "lifetimemoneyearned",
                    "buckme",
                    0x2535_0e5c,
                    "int64",
                    "221230",
                ),
                row(
                    "lifetimemoneyearned",
                    "buckme",
                    0xb363_4b85,
                    "int64",
                    "64400",
                ),
            ]),
            "fixture",
            false,
            1,
        );
        for (key, exact) in [
            ("stats.overpowers_health", "71"),
            ("stats.buffs_health", "27"),
            ("stats.overpowers_stamina", "146"),
            ("stats.buffs_stamina", "27"),
            ("stats.overpowers_focus", "141"),
            ("stats.buffs_focus", "28"),
        ] {
            assert!(model
                .values
                .iter()
                .any(|value| value.key == key && value.exact == exact));
        }
        assert!(model
            .values
            .iter()
            .all(|value| value.key != "stats.earned_buckme"));
    }

    #[test]
    fn offline_game_text_ids_resolve_selected_saved_favorites() {
        for (hash, expected) in [
            (0xb685_4c5f, "Island Dreams Boat Charters"),
            (0xbdcb_784e, "Chuck's Tackle & Shot"),
            (0xfab5_75e7, "Coastal Auto Care"),
            (0x4d22_8969, "The Rusty Anchor"),
            (0xf836_f261, "Po' Co Po'Boys"),
            (0xf021_8820, "Sub Sandwich"),
            (0xf768_0b7a, "Apple"),
            (0xe66a_67e8, "Gin and Tonic"),
            (0xf1e5_7a28, "Bench Press"),
            (0xe778_40dc, "Cycle"),
        ] {
            assert_eq!(confirmed_hash_game_label(hash), Some(expected));
        }
    }

    #[test]
    fn every_exact_completion_counter_has_a_game_screen_label_tuple() {
        for (qualifier, base, value_qualifier, owner, _) in CHECK_COUNTERS {
            assert_ne!(*qualifier, crate::stats::OPTIONAL_TASKS_QUALIFIER);
            assert!(
                crate::stats::CHECKLIST
                    .iter()
                    .any(|item| item.qualifier == *qualifier),
                "counter is not a checklist activity {qualifier:#010x}"
            );
            assert!(
                crate::stats_hash_db_catalog::SCREEN_LABEL_TRIPLES.contains(&(
                    *base,
                    *value_qualifier,
                    *owner
                )),
                "unverified checklist tuple {base:#010x}/{value_qualifier:#010x}/{owner:#010x}"
            );
        }
    }

    #[test]
    fn preserves_flag_semantics_and_localized_int64_formatting() {
        assert_eq!(
            format_exact("9007199254740993", Unit::Dollars, crate::i18n::Lang::En),
            "9,007,199,254,740,993"
        );
        assert_eq!(
            format_exact("true", Unit::Flag, crate::i18n::Lang::Pl),
            "Tak"
        );
        assert_eq!(
            format_exact("false", Unit::Flag, crate::i18n::Lang::Pl),
            "Nie"
        );
        assert_eq!(
            format_exact("999", Unit::Metres, crate::i18n::Lang::En),
            "999 m"
        );
        assert_eq!(
            format_exact("1274", Unit::Metres, crate::i18n::Lang::Pl),
            "1,3 km"
        );
        assert_eq!(
            format_exact("86400000", Unit::Milliseconds, crate::i18n::Lang::Pl),
            "24 godz."
        );
        assert_eq!(
            format_exact("3660000", Unit::Milliseconds, crate::i18n::Lang::En),
            "1 h 1 min"
        );
        assert_eq!(
            format_exact("215940000", Unit::Milliseconds, crate::i18n::Lang::Pl),
            "59 godz. 59 min"
        );
        assert_eq!(
            format_exact("0", Unit::Milliseconds, crate::i18n::Lang::En),
            "0 s"
        );
    }
}
