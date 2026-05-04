// mold -run cargo r --example display_info
// display_info DisplayInfo { id: 69, name: "HDMI-3", friendly_name: "HDMI-3", raw_handle: Output { res_id: 69 }, x: 0, y: 0, width: 1602, height: 901, width_mm: 527, height_mm: 296, rotation: 0.0, scale_factor: 1.1979166, frequency: 60.0, is_primary: true }

use display_info::DisplayInfo;

fn main() {
    let display_infos = DisplayInfo::all().unwrap();
    for display_info in display_infos {
        println!("display_info {display_info:?}");
    }
}
