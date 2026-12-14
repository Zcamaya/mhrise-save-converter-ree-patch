use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};

use crate::conversion::class_stream_offset;
use crate::{
  payload::{Array, ArrayValue, FieldValue, SavePayload},
  slots::{Bundle, SlotOptions, load_bundle},
};

const EQUIP_BOX_CLASS: u32 = 0xf050_9899;
const EQUIP_BOX_WEAPON_ARMOR_LIST: u32 = 0xa097_349e;
const TALISMAN_SKILL_IDS: u32 = 0x14ba_2cad;
const TALISMAN_SKILL_LEVELS: u32 = 0xb649_07ff;
const TALISMAN_DECORATION_SLOTS: u32 = 0x213c_9b3c;
const TALISMAN_ID_TYPE: u32 = 0x7975_c5dc;

// These are the game's numeric skill IDs, not an alphabetical skill list.
fn skill_name(id: i32) -> &'static str {
  match id {
    0 => "-",
    1 => "Attack Boost",
    2 => "Agitator",
    3 => "Peak Performance",
    4 => "Resentment",
    5 => "Resuscitate",
    6 => "Critical Eye",
    7 => "Critical Boost",
    8 => "Weakness Exploit",
    9 => "Latent Power",
    10 => "Maximum Might",
    11 => "Critical Element",
    12 => "Master's Touch",
    13 => "Fire Attack",
    14 => "Water Attack",
    15 => "Ice Attack",
    16 => "Thunder Attack",
    17 => "Dragon Attack",
    18 => "Poison Attack",
    19 => "Paralysis Attack",
    20 => "Sleep Attack",
    21 => "Blast Attack",
    22 => "Handicraft",
    23 => "Razor Sharp",
    24 => "Spare Shot",
    25 => "Protective Polish",
    26 => "Mind's Eye",
    27 => "Ballistics",
    28 => "Bludgeoner",
    29 => "Bow Charge Plus",
    30 => "Focus",
    31 => "Power Prolonger",
    32 => "Marathon Runner",
    33 => "Constitution",
    34 => "Stamina Surge",
    35 => "Guard",
    36 => "Guard Up",
    37 => "Offensive Guard",
    38 => "Critical Draw",
    39 => "Punishing Draw",
    40 => "Quick Sheath",
    41 => "Slugger",
    42 => "Stamina Thief",
    43 => "Affinity Sliding",
    44 => "Horn Maestro",
    45 => "Artillery",
    46 => "Load Shells",
    47 => "Special Ammo Boost",
    48 => "Normal / Rapid Up",
    49 => "Pierce Up",
    50 => "Spread Up",
    51 => "Ammo Up",
    52 => "Reload Speed",
    53 => "Recoil Down",
    54 => "Steadiness",
    55 => "Rapid Fire Up",
    56 => "Defense Boost",
    57 => "Divine Blessing",
    58 => "Recovery Up",
    59 => "Recovery Speed",
    60 => "Speed Eating",
    61 => "Earplugs",
    62 => "Windproof",
    63 => "Tremor Resistance",
    64 => "Bubbly Dance",
    65 => "Evade Window",
    66 => "Evade Extender",
    67 => "Fire Resistance",
    68 => "Water Resistance",
    69 => "Ice Resistance",
    70 => "Thunder Resistance",
    71 => "Dragon Resistance",
    72 => "Blight Resistance",
    73 => "Poison Resistance",
    74 => "Paralysis Resistance",
    75 => "Sleep Resistance",
    76 => "Stun Resistance",
    77 => "Muck Resistance",
    78 => "Blast Resistance",
    79 => "Botanist",
    80 => "Geologist",
    81 => "Partbreaker",
    82 => "Capture Master",
    83 => "Carving Master",
    84 => "Good Luck",
    85 => "Speed Sharpening",
    86 => "Bombardier",
    87 => "Mushroomancer",
    88 => "Item Prolonger",
    89 => "Wide-Range",
    90 => "Free Meal",
    91 => "Heroics",
    92 => "Fortify",
    93 => "Flinch Free",
    94 => "Jump Master",
    95 => "Carving Pro",
    96 => "Hunger Resistance",
    97 => "Leap of Faith",
    98 => "Diversion",
    99 => "Master Mounter",
    100 => "Chameleos Blessing",
    101 => "Kushala Blessing",
    102 => "Teostra Blessing",
    103 => "Dragonheart",
    104 => "Wirebug Whisperer",
    105 => "Wall Runner",
    106 => "Counterstrike",
    107 => "Rapid Morph",
    108 => "Hellfire Cloak",
    109 => "Wind Alignment",
    110 => "Thunder Alignment",
    111 => "Stormsoul",
    112 => "Blood Rite",
    113 => "Dereliction",
    114 => "Furious",
    115 => "Mail of Hellfire",
    116 => "Coalescence",
    117 => "Bloodlust",
    118 => "Defiance",
    119 => "Sneak Attack",
    120 => "Adrenaline Rush",
    121 => "Embolden",
    122 => "Redirection",
    123 => "Spiribird's Call",
    124 => "Charge Master",
    125 => "Foray",
    126 => "Tune-Up",
    127 => "Grinder (S)",
    128 => "Bladescale Hone",
    129 => "Wall Runner (Boost)",
    130 => "Element Exploit",
    131 => "Burst",
    132 => "Guts",
    133 => "Quick Breath",
    134 => "Status Trigger",
    135 => "Intrepid Heart",
    136 => "Buildup Boost",
    137 => "Berserk",
    138 => "Wind Mantle",
    139 => "Powder Mantle",
    140 => "Frostcraft",
    141 => "Dragon Conversion",
    142 => "Heaven-Sent",
    143 => "Frenzied Bloodlust",
    144 => "Blood Awakening",
    145 => "Strife",
    _ => "Unknown skill",
  }
}

fn field_text(talisman: &crate::payload::Class, hash: u32) -> Option<String> {
  talisman.fields.iter().find(|field| field.hash == hash).map(field_value_text)
}

fn decoration_slot_columns(counts: &str) -> [i32; 3] {
  let values: Vec<i32> = counts.split(',').filter_map(|value| value.trim().parse().ok()).collect();
  let mut slots = Vec::new();
  if values.len() >= 5 {
    for size in (1..=4).rev() {
      let count = values[if size == 4 { 4 } else { size }] as usize;
      slots.extend(std::iter::repeat_n(size as i32, count));
    }
  }
  [*slots.first().unwrap_or(&0), *slots.get(1).unwrap_or(&0), *slots.get(2).unwrap_or(&0)]
}

fn find_equipment_array(class: &crate::payload::Class) -> Option<&Array> {
  for field in &class.fields {
    if class.hash == EQUIP_BOX_CLASS && field.hash == EQUIP_BOX_WEAPON_ARMOR_LIST {
      if let FieldValue::Array(array) = &field.value {
        return Some(array);
      }
    }
    match &field.value {
      FieldValue::Class(child) => {
        if let Some(array) = find_equipment_array(child) {
          return Some(array);
        }
      }
      FieldValue::Array(array) => {
        for value in &array.values {
          if let ArrayValue::Class(child) = value {
            if let Some(found) = find_equipment_array(child) {
              return Some(found);
            }
          }
        }
      }
      _ => {}
    }
  }
  None
}

fn scalar_text(field: &crate::payload::Field) -> String {
  match &field.value {
    FieldValue::String(chars) => String::from_utf16_lossy(chars),
    FieldValue::Scalar { size, bytes } => {
      if *size == 1 {
        format!("{}", bytes.first().copied().unwrap_or(0))
      } else if *size == 4 && bytes.len() == 4 {
        format!("{}", i32::from_le_bytes(bytes.as_slice().try_into().unwrap_or([0; 4])))
      } else if *size == 8 && bytes.len() == 8 {
        format!("{}", i64::from_le_bytes(bytes.as_slice().try_into().unwrap_or([0; 8])))
      } else {
        format!("0x{}", bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>())
      }
    }
    FieldValue::Class(_) => "class".into(),
    FieldValue::Array(_) => "array".into(),
  }
}

fn array_text(array: &crate::payload::Array) -> String {
  let scalars: Vec<String> = array
    .values
    .iter()
    .map(|value| match value {
      ArrayValue::Scalar(bytes) if bytes.len() == 4 => {
        format!("{}", i32::from_le_bytes(bytes.as_slice().try_into().unwrap_or([0; 4])))
      }
      ArrayValue::Scalar(bytes) if bytes.len() == 8 => {
        format!("{}", i64::from_le_bytes(bytes.as_slice().try_into().unwrap_or([0; 8])))
      }
      ArrayValue::Scalar(bytes) if bytes.len() == 1 => {
        format!("{}", bytes.first().copied().unwrap_or(0))
      }
      ArrayValue::Scalar(bytes) => {
        format!("0x{}", bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>())
      }
      ArrayValue::String(chars) => String::from_utf16_lossy(chars),
      ArrayValue::Array(child) => array_text(child),
      ArrayValue::Class(class) => {
        let fields: Vec<String> =
          class.fields.iter().map(|field| field_value_text(field)).collect();
        format!("{{{}}}", fields.join(", "))
      }
    })
    .collect();
  scalars.join(", ")
}

fn field_value_text(field: &crate::payload::Field) -> String {
  match &field.value {
    FieldValue::Array(array) => array_text(array),
    _ => scalar_text(field),
  }
}

pub fn export_talismans(input: &Path, output: &Path, slot: u8, options: SlotOptions) -> Result<()> {
  ensure!(slot >= 1 && slot <= 3, "talisman export slot must be 1, 2 or 3");
  ensure!(
    output.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("txt")),
    "talisman export output must be a .txt file"
  );
  ensure!(
    output.parent().is_some_and(|parent| parent.is_dir()),
    "talisman export parent directory must already exist"
  );
  ensure!(!output.exists(), "talisman export path already exists");

  let bundle: Bundle = load_bundle(input, options).context("could not read the current save")?;
  let occupied = bundle.inspection.slots[usize::from(slot - 1)].occupied();
  ensure!(occupied, "cannot export talismans from an empty slot");
  let (plain, _) = bundle.roles.get(&slot).context("slot character data is missing")?;
  let payload =
    SavePayload::parse_at_offset(plain, class_stream_offset(bundle.inspection.platform))?;

  let mut equipment_array = None;
  for entry in &payload.entries {
    if let Some(array) = find_equipment_array(&entry.class) {
      equipment_array = Some(array);
      break;
    }
  }
  let equipment = equipment_array.with_context(|| "could not locate the equipment box array")?;

  let talismans: Vec<_> = equipment
    .values
    .iter()
    .enumerate()
    .filter_map(|(index, value)| match value {
      ArrayValue::Class(class) => {
        let id_type = class.fields.iter().find(|field| field.hash == TALISMAN_ID_TYPE)?;
        match &id_type.value {
          FieldValue::Scalar { size: 4, bytes } if bytes.len() == 4 => {
            let id_type = i32::from_le_bytes(bytes.as_slice().try_into().ok()?);
            (id_type == 3).then(|| (index + 1, class.as_ref().clone()))
          }
          _ => None,
        }
      }
      _ => None,
    })
    .collect();

  let source =
    input.file_name().map(|name| name.to_string_lossy()).unwrap_or_else(|| "save".into());
  let mut text = format!(
    "Monster Hunter Rise: Sunbreak talisman export\nSource: {}\nCharacter slot: {}\nTalismans found: {}\n#Format: Skill1,Points1,Skill2,Points2,Slot1,Slot2,Slot3\n",
    source,
    slot,
    talismans.len()
  );
  for (_, talisman) in &talismans {
    let slot_columns = field_text(talisman, TALISMAN_DECORATION_SLOTS)
      .map(|slots| decoration_slot_columns(&slots))
      .unwrap_or([0, 0, 0]);

    let mut skill1 = String::new();
    let mut points1 = String::new();
    let mut skill2 = String::new();
    let mut points2 = String::new();

    if let Some(ids) = field_text(talisman, TALISMAN_SKILL_IDS) {
      let levels = field_text(talisman, TALISMAN_SKILL_LEVELS);
      let values: Vec<&str> = ids.split(',').map(str::trim).collect();
      let level_values: Vec<&str> = levels
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect();
      for (index, skill) in values.iter().enumerate() {
        if *skill != "0" {
          let level = level_values.get(index).copied().unwrap_or("0");
          if let Ok(skill_id) = skill.parse::<i32>() {
            let name = skill_name(skill_id);
            let label = if name == "Unknown skill" {
              format!("Unknown skill #{skill_id}")
            } else {
              name.to_owned()
            };
            if index == 0 {
              skill1 = label;
              points1 = level.to_owned();
            } else if index == 1 {
              skill2 = label;
              points2 = level.to_owned();
            }
          }
        }
      }
    }
    text.push_str(&format!(
      "{skill1},{points1},{skill2},{points2},{},{},{}\n",
      slot_columns[0], slot_columns[1], slot_columns[2]
    ));
  }
  fs::write(output, text).context("could not write talisman export")?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::skill_name;

  #[test]
  fn resolves_save_skill_ids_to_game_names() {
    assert_eq!(skill_name(54), "Steadiness");
    assert_eq!(skill_name(104), "Wirebug Whisperer");
    assert_eq!(skill_name(145), "Strife");
    assert_eq!(skill_name(146), "Unknown skill");
  }
}
