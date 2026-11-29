// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn applies_each_key_independently_and_preserves_unknown_keys() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = env::temp_dir().join(format!("qalculite-settings-test-{stamp}.json"));
    fs::write(
        &path,
        r#"{"x": -230, "height": 420, "width": "bad", "future": true}"#,
    )
    .unwrap();

    let saved = load(&path).unwrap();
    assert_eq!(
        saved,
        WindowPreferences {
            x: Some(-230),
            height: Some(420),
            ..WindowPreferences::default()
        }
    );

    save(
        &path,
        &WindowPreferences {
            width: Some(500),
            theme: Some("Dusk".to_owned()),
            maximized: Some(false),
            ..WindowPreferences::default()
        },
    )
    .unwrap();
    let fields = read_values(&path).unwrap();
    assert_eq!(fields["future"], true);
    assert_eq!(
        load(&path).unwrap(),
        WindowPreferences {
            x: Some(-230),
            width: Some(500),
            height: Some(420),
            theme: Some("Dusk".to_owned()),
            maximized: Some(false),
            ..WindowPreferences::default()
        }
    );
    fs::remove_file(path).unwrap();
}
