use {
    smash::{
        lua2cpp::*,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::{lua_const::*, L2CValue, L2CAgent},
        hash40
    },
    smash_script::*,
    smashline::{*, Priority::*}
};

static mut WITCH_TIME_TIMER: [i32; 8] = [0; 8];
static mut SPECIAL_COOLDOWN: [i32; 8] = [0; 8];
static mut RNG_COUNTER: [u32; 8] = [0; 8];

// Neutral B & F-Tilt Sterne (bis zu 7 aktive Sterne)
static mut STAR_ACTIVE: [[bool; 7]; 8] = [[false; 7]; 8];
static mut STAR_TIMER: [[i32; 7]; 8] = [[0; 7]; 8];
static mut STAR_X: [[f32; 7]; 8] = [[0.0; 7]; 8];
static mut STAR_Y: [[f32; 7]; 8] = [[0.0; 7]; 8];
static mut STAR_DIR: [[f32; 7]; 8] = [[1.0; 7]; 8];
static mut NB_CHARGE: [i32; 8] = [0; 8];

// Side B Sprechblasen-Zyklus (0 = Zorn, 1 = Gelächter, 2 = Schock)
static mut SIDE_B_MODE: [i32; 8] = [0; 8];
static mut SIDE_B_TIMER: [i32; 8] = [0; 8];

// Up B Freier Flug + 45°-Spuckball
static mut UP_B_FLYING: [bool; 8] = [false; 8];
static mut UP_B_TIMER: [i32; 8] = [0; 8];
static mut SPIT_BALL_ACTIVE: [bool; 8] = [false; 8];
static mut SPIT_BALL_TIMER: [i32; 8] = [0; 8];
static mut SPIT_BALL_X: [f32; 8] = [0.0; 8];
static mut SPIT_BALL_Y: [f32; 8] = [0.0; 8];
static mut SPIT_BALL_VX: [f32; 8] = [0.0; 8];

// Down B Boden (5 Orbs) & Luft (2 Steuerbare Portale)
static mut DB_CHARGE: [i32; 8] = [0; 8];
static mut ORB_SALVO_TIMER: [i32; 8] = [0; 8];
static mut ORB_SALVO_X: [f32; 8] = [0.0; 8];
static mut ORB_SALVO_Y: [f32; 8] = [0.0; 8];
static mut ORB_SALVO_DIR: [f32; 8] = [1.0; 8];
static mut ORB_SALVO_POWER: [f32; 8] = [0.0; 8];

static mut PORTAL_CHARGING: [bool; 8] = [false; 8];
static mut PORTAL_CHARGE: [i32; 8] = [0; 8];
static mut PORTAL_TIMER: [i32; 8] = [0; 8];
static mut PORTAL_CENTER_X: [f32; 8] = [0.0; 8];
static mut PORTAL_Y: [f32; 8] = [0.0; 8];
static mut PORTAL_POWER: [f32; 8] = [0.0; 8];

// Smash & Tilts
static mut SMASH_TIMER: [i32; 8] = [0; 8];
static mut SMASH_TRIGGERED: [bool; 8] = [false; 8];
static mut FSMASH_BALL_ACTIVE: [bool; 8] = [false; 8];
static mut FSMASH_BALL_TIMER: [i32; 8] = [0; 8];
static mut FSMASH_BALL_X: [f32; 8] = [0.0; 8];
static mut FSMASH_BALL_Y: [f32; 8] = [0.0; 8];
static mut FSMASH_BALL_VX: [f32; 8] = [0.0; 8];

static mut GROUND_A_TIMER: [i32; 8] = [0; 8];
static mut GROUND_A_TRIGGERED: [bool; 8] = [false; 8];
static mut BURROW_ACTIVE: [bool; 8] = [false; 8];
static mut BURROW_TIMER: [i32; 8] = [0; 8];

// Aerials & Luft-Griff (Fair / Bair)
static mut CURRENT_AERIAL: [i32; 8] = [0; 8];
static mut AERIAL_TIMER: [i32; 8] = [0; 8];
static mut AERIAL_TRIGGERED: [bool; 8] = [false; 8];
static mut NAIR_CHARGE: [i32; 8] = [0; 8];
static mut AIR_GRAB_ACTIVE: [bool; 8] = [false; 8];
static mut AIR_GRAB_TIMER: [i32; 8] = [0; 8];
static mut AIR_GRAB_TARGET: [u32; 8] = [999; 8];

static mut UAIR_BALL_ACTIVE: [bool; 8] = [false; 8];
static mut UAIR_BALL_TIMER: [i32; 8] = [0; 8];
static mut UAIR_BALL_X: [f32; 8] = [0.0; 8];
static mut UAIR_BALL_Y: [f32; 8] = [0.0; 8];

static mut DAIR_PROJ_ACTIVE: [bool; 8] = [false; 8];
static mut DAIR_PROJ_TIMER: [i32; 8] = [0; 8];
static mut DAIR_PROJ_X: [f32; 8] = [0.0; 8];
static mut DAIR_PROJ_Y: [f32; 8] = [0.0; 8];
static mut DAIR_PROJ_STEP: [f32; 8] = [0.0; 8];

unsafe extern "C" fn spawn_star(entry_id: usize, x: f32, y: f32, dir: f32) {
    for i in 0..7 {
        if !STAR_ACTIVE[entry_id][i] {
            STAR_ACTIVE[entry_id][i] = true;
            STAR_TIMER[entry_id][i] = 55;
            STAR_X[entry_id][i] = x;
            STAR_Y[entry_id][i] = y;
            STAR_DIR[entry_id][i] = dir;
            break;
        }
    }
}

unsafe extern "C" fn daisy_fawful_frame(fighter: &mut L2CFighterCommon) {
    unsafe {
        let entry_id = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry_id >= 8 {
            return;
        }
        RNG_COUNTER[entry_id] = RNG_COUNTER[entry_id].wrapping_add(1);
        let status_kind = StatusModule::status_kind(fighter.module_accessor);
        let motion_kind = MotionModule::motion_kind(fighter.module_accessor);
        let is_air = StatusModule::situation_kind(fighter.module_accessor) == *SITUATION_KIND_AIR;
        let is_holding_b = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);
        let is_holding_a = ControlModule::check_button_on(fighter.module_accessor, *CONTROL_PAD_BUTTON_ATTACK);
        let my_pos = PostureModule::pos(fighter.module_accessor);
        let lr = PostureModule::lr(fighter.module_accessor);

        if SPECIAL_COOLDOWN[entry_id] > 0 {
            SPECIAL_COOLDOWN[entry_id] -= 1;
        }

        // --- 1. NEUTRAL B (Strahlenpistole: 3, 5 oder 7 wirbelnde Sterne!) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N {
            KineticModule::clear_speed_all(fighter.module_accessor);
            if is_holding_b && NB_CHARGE[entry_id] < 70 {
                NB_CHARGE[entry_id] += 1;
                if NB_CHARGE[entry_id] % 6 == 0 {
                    macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 8, 0, 0, 0, 0.9 + (NB_CHARGE[entry_id] as f32 * 0.015), 0, 0, 0, 0, 0, 0, true);
                }
            } else if SPECIAL_COOLDOWN[entry_id] == 0 {
                SPECIAL_COOLDOWN[entry_id] = 24;
                let count = if NB_CHARGE[entry_id] >= 55 { 7 } else if NB_CHARGE[entry_id] >= 25 { 5 } else { 3 };
                NB_CHARGE[entry_id] = 0;
                for s in 0..count {
                    let spread_y = ((s as f32) - (count as f32 / 2.0)) * 3.0;
                    spawn_star(entry_id, (*my_pos).x + (lr * 9.0), (*my_pos).y + 8.0 + spread_y, lr);
                }
                let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
                StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
            }
        } else {
            NB_CHARGE[entry_id] = 0;
        }

        // --- AKTIVE STERNE (Erst im Kreis wirbeln, dann geradeaus rasen!) ---
        for i in 0..7 {
            if STAR_ACTIVE[entry_id][i] {
                STAR_TIMER[entry_id][i] -= 1;
                let elapsed = 55 - STAR_TIMER[entry_id][i];
                if elapsed <= 16 {
                    let angle = (elapsed as f32) * 0.45;
                    STAR_X[entry_id][i] += angle.cos() * 1.4 * STAR_DIR[entry_id][i];
                    STAR_Y[entry_id][i] += angle.sin() * 1.4;
                } else {
                    STAR_X[entry_id][i] += STAR_DIR[entry_id][i] * 3.2;
                }
                let rel_z = (STAR_X[entry_id][i] - (*my_pos).x) * lr;
                let rel_y = STAR_Y[entry_id][i] - (*my_pos).y;
                if STAR_TIMER[entry_id][i] % 2 == 0 {
                    macros::EFFECT(fighter, Hash40::new("sys_starrod_bullet"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
                }
                if i == 0 || i == 1 || i == 2 {
                    macros::ATTACK(fighter, i as u64, 0, Hash40::new("top"), 6.5, 361, 75, 0, 28, 3.8, 0.0, rel_y, rel_z, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
                }
                if STAR_TIMER[entry_id][i] <= 0 {
                    STAR_ACTIVE[entry_id][i] = false;
                    if i <= 2 {
                        AttackModule::clear(fighter.module_accessor, i as u64, false);
                    }
                }
            }
        }

        // --- 2. SIDE B (Deutsche Sprechblasen: Zorn / Gelächter / Schock!) ---
        if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S && SPECIAL_COOLDOWN[entry_id] == 0 {
            SPECIAL_COOLDOWN[entry_id] = 28;
            SIDE_B_TIMER[entry_id] = 20;
            SIDE_B_MODE[entry_id] = (SIDE_B_MODE[entry_id] + 1) % 3;
            let mode = SIDE_B_MODE[entry_id];
            // Leuchtende Sprechblasen-Wolke über Krankfrieds Kopf
            macros::EFFECT(fighter, Hash40::new("sys_appeal_s"), Hash40::new("top"), 0, 20, 0, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
            if mode == 0 {
                // "ICH HABE ZORN!" -> Rote Feuer-Explosion + Super-Rüstung
                DamageModule::set_no_reaction_mode_status(fighter.module_accessor, *DAMAGE_NO_REACTION_MODE_ALWAYS, -1.0, -1.0, -1);
                macros::EFFECT(fighter, Hash40::new("sys_flame"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 15.0, 45, 98, 0, 48, 12.0, 0.0, 8.0, 0.0, None, None, None, 1.3, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_MAGIC);
            } else if mode == 1 {
                // "ICH HABE GELÄCHTER!" -> Schockwellen-Lache mit Betäubung (Stun)
                macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.5, 0, 0, 0, 0, 0, 0, true);
                macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 8.0, 361, 10, 0, 10, 13.0, 0.0, 8.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
            } else {
// "ICH HABE SCHOCK!" -> Friert Gegner vor Krankfried ein!
macros::EFFECT(fighter, Hash40::new("sys_ice"), Hash40::new("top"), 0, 8, 10, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 3, 0, Hash40::new("top"), 11.0, 361, 60, 0, 25, 11.0, 0.0, 8.0, 10.0, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ICE, *ATTACK_REGION_MAGIC);
}
let next_st = if is_air { *FIGHTER_STATUS_KIND_FALL } else { *FIGHTER_STATUS_KIND_WAIT };
StatusModule::change_status_request_from_script(fighter.module_accessor, next_st, true);
}
if SIDE_B_TIMER[entry_id] > 0 {
SIDE_B_TIMER[entry_id] -= 1;
if SIDE_B_TIMER[entry_id] == 12 {
AttackModule::clear(fighter.module_accessor, 3, false);
}
if SIDE_B_TIMER[entry_id] == 0 {
DamageModule::reset_no_reaction_mode_status(fighter.module_accessor);
}
}
// --- 3. UP B (Kleine Explosion + Freies 360°-Fliegen + A=45°-Zeitlupenball / B=Abbruch!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 20;
UP_B_FLYING[entry_id] = true;
UP_B_TIMER[entry_id] = 240; // Bis zu 4 Sekunden freier Flug!
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 0, 0, 0, 0, 1.3, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 4, 0, Hash40::new("top"), 9.0, 85, 75, 0, 35, 9.0, 0.0, 6.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: 2.2, z: 0.0 });
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
if UP_B_FLYING[entry_id] {
UP_B_TIMER[entry_id] -= 1;
if UP_B_TIMER[entry_id] == 232 {
AttackModule::clear(fighter.module_accessor, 4, false);
}
let sx = ControlModule::get_stick_x(fighter.module_accessor);
let sy = ControlModule::get_stick_y(fighter.module_accessor);
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: sx * 1.9, y: sy * 1.9, z: 0.0 });
if UP_B_TIMER[entry_id] % 4 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
}
// A drücken im Flug -> 45°-Spuckball mit Zeitlupe beim Aufprall!
if ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_ATTACK) {
SPIT_BALL_ACTIVE[entry_id] = true;
SPIT_BALL_TIMER[entry_id] = 45;
SPIT_BALL_X[entry_id] = (*my_pos).x + (lr * 6.0);
SPIT_BALL_Y[entry_id] = (*my_pos).y + 4.0;
SPIT_BALL_VX[entry_id] = lr * 2.4;
}
// B drücken oder Timer abgelaufen -> Flug sofort beenden!
if (ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL) && SPECIAL_COOLDOWN[entry_id] == 0)
|| UP_B_TIMER[entry_id] <= 0
|| !is_air
{
UP_B_FLYING[entry_id] = false;
UP_B_TIMER[entry_id] = 0;
}
}
// --- AKTIVER 45°-SPUCKBALL AUS UP-B ---
if SPIT_BALL_ACTIVE[entry_id] {
SPIT_BALL_TIMER[entry_id] -= 1;
SPIT_BALL_X[entry_id] += SPIT_BALL_VX[entry_id];
SPIT_BALL_Y[entry_id] -= 2.4;
let rel_z = (SPIT_BALL_X[entry_id] - (*my_pos).x) * lr;
let rel_y = SPIT_BALL_Y[entry_id] - (*my_pos).y;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), 11.0, 60, 80, 0, 35, 6.5, 0.0, rel_y, rel_z, None, None, None, 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
let hit_enemy = AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT);
if hit_enemy || SPIT_BALL_Y[entry_id] <= 0.0 || SPIT_BALL_TIMER[entry_id] <= 0 {
SPIT_BALL_ACTIVE[entry_id] = false;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 5, 0, Hash40::new("top"), 12.0, 70, 85, 0, 40, 13.0, 0.0, rel_y, rel_z, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
if WITCH_TIME_TIMER[entry_id] < 120 {
WITCH_TIME_TIMER[entry_id] = 120; // 2 Sekunden Zeitlupe!
}
SPECIAL_COOLDOWN[entry_id] = 10;
}
} else if SPECIAL_COOLDOWN[entry_id] == 4 {
AttackModule::clear(fighter.module_accessor, 5, false);
}
// --- 4. DOWN B (Boden: 5 kreisende Kugeln -> 4s Linie | Luft: 2 Steuerbare Portale mit Boden-Strahl!) ---
if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW {
KineticModule::clear_speed_all(fighter.module_accessor);
if is_air {
// LUFT: Portale aufladen
if is_holding_b && PORTAL_CHARGE[entry_id] < 70 {
PORTAL_CHARGING[entry_id] = true;
PORTAL_CHARGE[entry_id] += 1;
if PORTAL_CHARGE[entry_id] % 6 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 16, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, -16, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
SPECIAL_COOLDOWN[entry_id] = 25;
let power = (PORTAL_CHARGE[entry_id] as f32) / 70.0;
PORTAL_CHARGING[entry_id] = false;
PORTAL_CHARGE[entry_id] = 0;
PORTAL_TIMER[entry_id] = 90 + (power * 60.0) as i32;
PORTAL_CENTER_X[entry_id] = (*my_pos).x;
PORTAL_Y[entry_id] = (*my_pos).y + 8.0;
PORTAL_POWER[entry_id] = power;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
// BODEN: 5 Kugeln kreisen um Krankfried + Schutz-Schaden beim Aufladen!
if is_holding_b && DB_CHARGE[entry_id] < 75 {
DB_CHARGE[entry_id] += 1;
let grow = 0.8 + (DB_CHARGE[entry_id] as f32 * 0.015);
if DB_CHARGE[entry_id] % 3 == 0 {
for k in 0..5 {
let ang = (DB_CHARGE[entry_id] as f32 * 0.2) + (k as f32 * 1.256);
let oz = ang.cos() * (10.0 + grow * 3.0);
let oy = 8.0 + ang.sin() * 4.0;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, oy, oz, 0.0, 0.0, 0.0, grow, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
// Minimaler Schutz-Schaden, wenn Gegner von vorne reinläuft
if DB_CHARGE[entry_id] % 10 == 0 {
macros::ATTACK(fighter, 6, 0, Hash40::new("top"), 1.5, 361, 15, 0, 15, 11.0 + grow * 2.0, 0.0, 7.0, 0.0, None, None, None, 0.2, 0.2, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
} else if SPECIAL_COOLDOWN[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 6, false);
SPECIAL_COOLDOWN[entry_id] = 25;
ORB_SALVO_POWER[entry_id] = (DB_CHARGE[entry_id] as f32) / 75.0;
DB_CHARGE[entry_id] = 0;
ORB_SALVO_TIMER[entry_id] = 240; // 4 Sekunden lang!
ORB_SALVO_X[entry_id] = (*my_pos).x + (lr * 10.0);
ORB_SALVO_Y[entry_id] = (*my_pos).y + 8.0;
ORB_SALVO_DIR[entry_id] = lr;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
}
} else {
DB_CHARGE[entry_id] = 0;
PORTAL_CHARGE[entry_id] = 0;
}
// --- AKTIVE 5-ORB-LINIE (4 Sekunden nach vorne) ---
if ORB_SALVO_TIMER[entry_id] > 0 {
ORB_SALVO_TIMER[entry_id] -= 1;
let p = ORB_SALVO_POWER[entry_id];
ORB_SALVO_X[entry_id] += ORB_SALVO_DIR[entry_id] * 1.4;
let base_z = (ORB_SALVO_X[entry_id] - (*my_pos).x) * lr;
let rel_y = ORB_SALVO_Y[entry_id] - (*my_pos).y;
if ORB_SALVO_TIMER[entry_id] % 2 == 0 {
for k in 0..5 {
let line_z = base_z - (k as f32 * 5.0 * ORB_SALVO_DIR[entry_id] * lr);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, line_z, 0.0, 0.0, 0.0, 1.0 + p * 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
let dmg = 10.0 + (p * 18.0);
let rad = 5.0 + (p * 4.5);
macros::ATTACK(fighter, 6, 0, Hash40::new("top"), dmg, 42, 95, 0, 42, rad, 0.0, rel_y, base_z, Some(0.0), Some(rel_y), Some(base_z - 18.0), 1.1, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
if ORB_SALVO_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 6, false);
}
}
// --- AKTIVE 2 STEUERBARE PORTALE (Luft Down-B) ---
if PORTAL_TIMER[entry_id] > 0 {
PORTAL_TIMER[entry_id] -= 1;
let sx = ControlModule::get_stick_x(fighter.module_accessor);
PORTAL_CENTER_X[entry_id] += sx * 2.1;
let p = PORTAL_POWER[entry_id];
let left_z = ((PORTAL_CENTER_X[entry_id] - 18.0) - (*my_pos).x) * lr;
let right_z = ((PORTAL_CENTER_X[entry_id] + 18.0) - (*my_pos).x) * lr;
let top_y = PORTAL_Y[entry_id] - (*my_pos).y;
let bot_y = top_y - 48.0;
if PORTAL_TIMER[entry_id] % 2 == 0 {
for step in 0..5 {
let sy = top_y - (step as f32 * 10.0);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, sy, left_z, 0.0, 0.0, 0.0, 1.2 + p * 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, sy, right_z, 0.0, 0.0, 0.0, 1.2 + p * 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
}
}
if PORTAL_TIMER[entry_id] % 6 == 0 {
let beam_dmg = 2.5 + (p * 3.0);
macros::ATTACK(fighter, 7, 0, Hash40::new("top"), beam_dmg, 270, 40, 0, 20, 4.5 + p * 2.0, 0.0, top_y, left_z, Some(0.0), Some(bot_y), Some(left_z), 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 8, 0, Hash40::new("top"), beam_dmg, 270, 40, 0, 20, 4.5 + p * 2.0, 0.0, top_y, right_z, Some(0.0), Some(bot_y), Some(right_z), 0.4, 0.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_MAGIC);
} else if PORTAL_TIMER[entry_id] % 6 == 3 {
AttackModule::clear(fighter.module_accessor, 7, false);
AttackModule::clear(fighter.module_accessor, 8, false);
}
if PORTAL_TIMER[entry_id] == 0 {
AttackModule::clear(fighter.module_accessor, 7, false);
AttackModule::clear(fighter.module_accessor, 8, false);
}
}
// --- 5. SMASH ATTACKS (Alle mit Zeitlupen-Verlangsamung!) ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD {
// Down Smash Aufladen -> Krankfried wird komplett lila!
ColorBlendModule::set_main_color(fighter.module_accessor, &Vector4f { x: 0.55, y: 0.1, z: 0.95, w: 1.0 }, &Vector4f { x: 0.3, y: 0.0, z: 0.6, w: 1.0 }, 0.85, 0.85, 5, true);
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4 {
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] >= 10 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
ColorBlendModule::cancel_main_color(fighter.module_accessor, 0);
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.2, 0, 0, 0, 0, 0, 0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 2.8, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 15.0, 50, 92, 0, 42, 14.0, 0.0, 8.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if SMASH_TIMER[entry_id] <= 16 && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 120 { WITCH_TIME_TIMER[entry_id] = 120; }
}
if SMASH_TIMER[entry_id] == 17 { AttackModule::clear(fighter.module_accessor, 9, false); }
if SMASH_TIMER[entry_id] >= 25 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4 {
// Forward Smash -> Lilaner Zeitlupen-Ball nach vorne
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] >= 10 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
FSMASH_BALL_ACTIVE[entry_id] = true;
FSMASH_BALL_TIMER[entry_id] = 45;
FSMASH_BALL_X[entry_id] = (*my_pos).x + (lr * 10.0);
FSMASH_BALL_Y[entry_id] = (*my_pos).y + 8.0;
FSMASH_BALL_VX[entry_id] = lr * 2.9;
}
if SMASH_TIMER[entry_id] >= 22 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4 {
// Up Smash -> Hochsprung + riesige Zeitlupen-Schockwelle in der Luft
SMASH_TIMER[entry_id] += 1;
if SMASH_TIMER[entry_id] == 4 {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: 2.6, z: 0.0 });
}
if SMASH_TIMER[entry_id] >= 11 && !SMASH_TRIGGERED[entry_id] {
SMASH_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 9, 0, Hash40::new("top"), 14.0, 85, 90, 0, 42, 16.0, 0.0, 8.0, 0.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if SMASH_TIMER[entry_id] <= 17 && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 120 { WITCH_TIME_TIMER[entry_id] = 120; }
}
if SMASH_TIMER[entry_id] == 18 { AttackModule::clear(fighter.module_accessor, 9, false); }
if SMASH_TIMER[entry_id] >= 25 {
SMASH_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
SMASH_TRIGGERED[entry_id] = false;
SMASH_TIMER[entry_id] = 0;
if status_kind != *FIGHTER_STATUS_KIND_ATTACK_LW4_START {
ColorBlendModule::cancel_main_color(fighter.module_accessor, 0);
}
}
// Aktiver Forward-Smash-Ball
if FSMASH_BALL_ACTIVE[entry_id] {
FSMASH_BALL_TIMER[entry_id] -= 1;
FSMASH_BALL_X[entry_id] += FSMASH_BALL_VX[entry_id];
let rel_z = (FSMASH_BALL_X[entry_id] - (*my_pos).x) * lr;
let rel_y = FSMASH_BALL_Y[entry_id] - (*my_pos).y;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 10, 0, Hash40::new("top"), 14.5, 42, 92, 0, 42, 6.5, 0.0, rel_y, rel_z, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 120 { WITCH_TIME_TIMER[entry_id] = 120; }
}
if FSMASH_BALL_TIMER[entry_id] <= 0 {
FSMASH_BALL_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 10, false);
}
}
// --- 6. TILTS & DASH ATTACK ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI3 {
// Up Tilt -> Kurzer Sprung + kleine Zeitlupen-Explosion
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 3 {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: 1.7, z: 0.0 });
}
if GROUND_A_TIMER[entry_id] == 8 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.9, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 11, 0, Hash40::new("top"), 9.5, 85, 80, 0, 35, 9.5, 0.0, 8.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
}
if GROUND_A_TIMER[entry_id] <= 14 && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 90 { WITCH_TIME_TIMER[entry_id] = 90; }
}
if GROUND_A_TIMER[entry_id] == 14 { AttackModule::clear(fighter.module_accessor, 11, false); }
if GROUND_A_TIMER[entry_id] >= 20 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3 && !BURROW_ACTIVE[entry_id] {
// Down Tilt -> In den Boden einsinken!
BURROW_ACTIVE[entry_id] = true;
BURROW_TIMER[entry_id] = 240; // Bis zu 4 Sekunden unter der Erde
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S3 {
// Forward Tilt -> Pistolen-Schlag + 20% Chance auf wirbelnden Stern!
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] == 6 && !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::ATTACK(fighter, 11, 0, Hash40::new("top"), 8.5, 361, 82, 0, 32, 6.0, 0.0, 7.0, 9.0, None, None, None, 0.9, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH);
if RNG_COUNTER[entry_id] % 5 == 0 {
// 20% Chance auf Stern-Projektil!
spawn_star(entry_id, (*my_pos).x + (lr * 10.0), (*my_pos).y + 8.0, lr);
}
}
if GROUND_A_TIMER[entry_id] == 12 { AttackModule::clear(fighter.module_accessor, 11, false); }
if GROUND_A_TIMER[entry_id] >= 18 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_DASH {
// Dash Attack -> Lila Energie-Sturm + Zeitlupe
GROUND_A_TIMER[entry_id] += 1;
if GROUND_A_TIMER[entry_id] >= 4 && GROUND_A_TIMER[entry_id] <= 12 {
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: lr * 2.5, y: 0.0, z: 0.0 });
if GROUND_A_TIMER[entry_id] % 2 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 7, 4, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
}
if !GROUND_A_TRIGGERED[entry_id] {
GROUND_A_TRIGGERED[entry_id] = true;
macros::ATTACK(fighter, 11, 0, Hash40::new("top"), 10.0, 50, 82, 0, 38, 7.5, 0.0, 7.0, 4.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
if GROUND_A_TIMER[entry_id] <= 13 && AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 90 { WITCH_TIME_TIMER[entry_id] = 90; }
}
if GROUND_A_TIMER[entry_id] == 13 { AttackModule::clear(fighter.module_accessor, 11, false); }
if GROUND_A_TIMER[entry_id] >= 20 {
GROUND_A_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true);
}
} else {
GROUND_A_TRIGGERED[entry_id] = false;
GROUND_A_TIMER[entry_id] = 0;
}
// --- AKTIVES BODEN-ABTAUCHEN (Down Tilt) ---
if BURROW_ACTIVE[entry_id] {
BURROW_TIMER[entry_id] -= 1;
HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_XLU), 0);
ModelModule::set_mesh_visibility(fighter.module_accessor, Hash40::new("all"), false);
let sx = ControlModule::get_stick_x(fighter.module_accessor);
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: sx * 1.8, y: 0.0, z: 0.0 });
if BURROW_TIMER[entry_id] % 4 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_smoke"), Hash40::new("top"), 0, 1, 0, 0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, true);
}
let jumped = ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_JUMP)
|| ControlModule::get_stick_y(fighter.module_accessor) > 0.65;
if jumped || BURROW_TIMER[entry_id] <= 0 || is_air {
BURROW_ACTIVE[entry_id] = false;
HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_NORMAL), 0);
ModelModule::set_mesh_visibility(fighter.module_accessor, Hash40::new("all"), true);
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: 0.0, y: 2.3, z: 0.0 });
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_JUMP, true);
}
}
// --- 7. ALLE 5 LUFTANGRIFFE ---
if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR {
if CURRENT_AERIAL[entry_id] == 0 {
if motion_kind == hash40("attack_air_hi") { CURRENT_AERIAL[entry_id] = 1; }
else if motion_kind == hash40("attack_air_lw") { CURRENT_AERIAL[entry_id] = 2; }
else if motion_kind == hash40("attack_air_f") { CURRENT_AERIAL[entry_id] = 3; }
else if motion_kind == hash40("attack_air_b") { CURRENT_AERIAL[entry_id] = 4; }
else if motion_kind == hash40("attack_air_n") { CURRENT_AERIAL[entry_id] = 5; }
}
AERIAL_TIMER[entry_id] += 1;
if CURRENT_AERIAL[entry_id] == 5 {
// NEUTRAL AIR: Aufladbare Eis-Schockwelle beim Halten von A!
if is_holding_a && NAIR_CHARGE[entry_id] < 50 {
NAIR_CHARGE[entry_id] += 1;
if NAIR_CHARGE[entry_id] % 5 == 0 {
macros::EFFECT(fighter, Hash40::new("sys_ice"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 0.8 + (NAIR_CHARGE[entry_id] as f32 * 0.02), 0, 0, 0, 0, 0, 0, true);
}
} else if !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
let p = NAIR_CHARGE[entry_id] as f32 / 50.0;
NAIR_CHARGE[entry_id] = 0;
let rad = 9.0 + p * 11.0;
macros::EFFECT(fighter, Hash40::new("sys_ice"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1.5 + p * 1.8, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 12, 0, Hash40::new("top"), 8.0 + p * 8.0, 361, 65, 0, 28, rad, 0.0, 8.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_ice"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ICE, *ATTACK_REGION_MAGIC);
}
} else if AERIAL_TIMER[entry_id] == 6 && !AERIAL_TRIGGERED[entry_id] {
AERIAL_TRIGGERED[entry_id] = true;
if CURRENT_AERIAL[entry_id] == 1 {
// UP AIR: Dunkler Zeitlupen-Ball gerade nach oben
UAIR_BALL_ACTIVE[entry_id] = true;
UAIR_BALL_TIMER[entry_id] = 35;
UAIR_BALL_X[entry_id] = (*my_pos).x;
UAIR_BALL_Y[entry_id] = (*my_pos).y + 14.0;
} else if CURRENT_AERIAL[entry_id] == 2 {
// DOWN AIR: Zwei dunkle Meteor-Projektile links und rechts
DAIR_PROJ_ACTIVE[entry_id] = true;
DAIR_PROJ_TIMER[entry_id] = 30;
DAIR_PROJ_X[entry_id] = (*my_pos).x;
DAIR_PROJ_Y[entry_id] = (*my_pos).y + 4.0;
DAIR_PROJ_STEP[entry_id] = 8.0;
} else if CURRENT_AERIAL[entry_id] == 3 || CURRENT_AERIAL[entry_id] == 4 {
// FORWARD & BACK AIR: Luft-Griff-Hitbox (fängt Gegner!)
let z_off = if CURRENT_AERIAL[entry_id] == 3 { 10.0 } else { -10.0 };
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0, 8, z_off, 0, 0, 0, 1.4, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 12, 0, Hash40::new("top"), 3.0, 361, 0, 0, 0, 8.5, 0.0, 8.0, z_off, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}
}
// Prüft ob Forward Air oder Back Air den Gegner gefangen hat -> Luft-Flug-Griff starten!
if (CURRENT_AERIAL[entry_id] == 3 || CURRENT_AERIAL[entry_id] == 4) && AERIAL_TIMER[entry_id] >= 6 && AERIAL_TIMER[entry_id] <= 14 {
if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) && !AIR_GRAB_ACTIVE[entry_id] {
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let t_boma = sv_battle_object::module_accessor(obj_id);
if !t_boma.is_null() && obj_id != my_id {
AIR_GRAB_ACTIVE[entry_id] = true;
AIR_GRAB_TIMER[entry_id] = 110; // ~1,8 Sekunden mit Gegner fliegen!
AIR_GRAB_TARGET[entry_id] = obj_id;
AttackModule::clear(fighter.module_accessor, 12, false);
break;
}
}
}
}
if AERIAL_TIMER[entry_id] >= 16 && !is_holding_a && !AIR_GRAB_ACTIVE[entry_id] {
AttackModule::clear(fighter.module_accessor, 12, false);
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else {
CURRENT_AERIAL[entry_id] = 0;
AERIAL_TIMER[entry_id] = 0;
AERIAL_TRIGGERED[entry_id] = false;
NAIR_CHARGE[entry_id] = 0;
}
// --- AKTIVER LUFT-GRIFF (Mit gefangenem Gegner fliegen & wegwerfen!) ---
if AIR_GRAB_ACTIVE[entry_id] {
AIR_GRAB_TIMER[entry_id] -= 1;
let sx = ControlModule::get_stick_x(fighter.module_accessor);
let sy = ControlModule::get_stick_y(fighter.module_accessor);
KineticModule::clear_speed_all(fighter.module_accessor);
KineticModule::add_speed(fighter.module_accessor, &Vector3f { x: sx * 1.9, y: sy * 1.9, z: 0.0 });
let t_boma = sv_battle_object::module_accessor(AIR_GRAB_TARGET[entry_id]);
if !t_boma.is_null() {
KineticModule::clear_speed_all(t_boma);
PostureModule::set_pos(t_boma, &Vector3f {
x: (*my_pos).x + (lr * 8.0),
y: (*my_pos).y + 2.0,
z: (*my_pos).z
});
}
// Per A-Knopf (nach Start) oder Timer-Ende -> Kraftvoller Wurf!
let throw_now = (AIR_GRAB_TIMER[entry_id] < 95 && ControlModule::check_button_trigger(fighter.module_accessor, *CONTROL_PAD_BUTTON_ATTACK))
|| AIR_GRAB_TIMER[entry_id] <= 0;
if throw_now {
AIR_GRAB_ACTIVE[entry_id] = false;
macros::EFFECT(fighter, Hash40::new("sys_bomb_d"), Hash40::new("top"), 0, 6, 10, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0, true);
macros::ATTACK(fighter, 12, 0, Hash40::new("top"), 14.0, 45, 98, 0, 48, 13.0, 0.0, 6.0, 9.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_MAGIC);
SPECIAL_COOLDOWN[entry_id] = 12;
StatusModule::change_status_request_from_script(fighter.module_accessor, *FIGHTER_STATUS_KIND_FALL, true);
}
} else if SPECIAL_COOLDOWN[entry_id] == 6 {
AttackModule::clear(fighter.module_accessor, 12, false);
}
// --- AKTIVER UP-AIR ZEITLUPEN-BALL ---
if UAIR_BALL_ACTIVE[entry_id] {
UAIR_BALL_TIMER[entry_id] -= 1;
UAIR_BALL_Y[entry_id] += 2.8;
let rel_z = (UAIR_BALL_X[entry_id] - (*my_pos).x) * lr;
let rel_y = UAIR_BALL_Y[entry_id] - (*my_pos).y;
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, rel_z, 0.0, 0.0, 0.0, 1.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 13, 0, Hash40::new("top"), 10.5, 85, 85, 0, 35, 6.0, 0.0, rel_y, rel_z, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT) {
if WITCH_TIME_TIMER[entry_id] < 100 { WITCH_TIME_TIMER[entry_id] = 100; }
}
if UAIR_BALL_TIMER[entry_id] <= 0 {
UAIR_BALL_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 13, false);
}
}
// --- AKTIVE DOWN-AIR METEOR-PROJEKTILE (Links & Rechts) ---
if DAIR_PROJ_ACTIVE[entry_id] {
DAIR_PROJ_TIMER[entry_id] -= 1;
DAIR_PROJ_STEP[entry_id] += 1.6;
DAIR_PROJ_Y[entry_id] -= 2.4;
let rel_y = DAIR_PROJ_Y[entry_id] - (*my_pos).y;
let st = DAIR_PROJ_STEP[entry_id];
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, st, 0.0, 0.0, 0.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::EFFECT(fighter, Hash40::new("sys_hit_purple"), Hash40::new("top"), 0.0, rel_y, -st, 0.0, 0.0, 0.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, true);
macros::ATTACK(fighter, 13, 0, Hash40::new("top"), 10.0, 270, 75, 0, 30, 5.5, 0.0, rel_y, st, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
macros::ATTACK(fighter, 14, 0, Hash40::new("top"), 10.0, 270, 75, 0, 30, 5.5, 0.0, rel_y, -st, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_purple"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
if DAIR_PROJ_TIMER[entry_id] <= 0 {
DAIR_PROJ_ACTIVE[entry_id] = false;
AttackModule::clear(fighter.module_accessor, 13, false);
AttackModule::clear(fighter.module_accessor, 14, false);
}
}
// --- 8. AKTIVE WITCH TIME (Zeitlupe) ---
if WITCH_TIME_TIMER[entry_id] > 0 {
WITCH_TIME_TIMER[entry_id] -= 1;
let my_id = (*fighter.module_accessor).battle_object_id;
for obj_id in 0..8 {
let target_boma = sv_battle_object::module_accessor(obj_id);
if !target_boma.is_null() && obj_id != my_id {
SlowModule::set(target_boma, 3, 2, 0, false, 0);
}
}
}
}
}
pub fn install() {
Agent::new("daisy")
.on_line(Main, daisy_fawful_frame)
.install();
}
