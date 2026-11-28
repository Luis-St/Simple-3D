//! The ready-made forms offered beside each primitive's defaults.

use super::*;

#[test]
fn every_primitive_has_presets_that_change_only_its_own_parameters() {
    for spec in REGISTRY {
        assert!(!spec.presets().is_empty(), "{} has no presets", spec.type_id);
        for preset in spec.presets() {
            for (key, value) in preset.values {
                let param = spec.param(key).unwrap_or_else(|| panic!("{}: no parameter {key}", spec.type_id));
                assert_eq!(
                    std::mem::discriminant(value),
                    std::mem::discriminant(&param.default),
                    "{} / {}: {key} is the wrong kind",
                    spec.type_id,
                    preset.label
                );
                if let (ParamKind::Choice { options }, ParamValue::Choice(chosen)) = (param.kind, value) {
                    assert!((*chosen as usize) < options.len(), "{} / {}: {key}", spec.type_id, preset.label);
                }
            }
        }
    }
}

#[test]
fn every_preset_is_kept_as_written_and_differs_from_the_defaults() {
    for spec in REGISTRY {
        let mut seen = vec![("Default", spec.default_params())];
        for preset in spec.presets() {
            let params = spec.params_with(preset.values);
            for (key, value) in preset.values {
                assert_eq!(params[*key], *value, "{} / {}: {key} does not fit the shape", spec.type_id, preset.label);
                let shown = spec.param_visible(spec.param(key).unwrap(), &params);
                assert!(shown, "{} / {}: {key} has no effect", spec.type_id, preset.label);
            }
            for (label, other) in &seen {
                assert_ne!(&params, other, "{}: {} is the same as {label}", spec.type_id, preset.label);
                assert_ne!(preset.label, *label, "{}: two presets share a name", spec.type_id);
            }
            seen.push((preset.label, params));
        }
    }
}

#[test]
fn every_preset_builds_a_closed_solid() {
    for spec in REGISTRY {
        for preset in spec.presets() {
            let mesh = (spec.build)(&spec.params_with(preset.values), 24);
            assert!(mesh.triangle_count() > 0, "{} / {}: empty mesh", spec.type_id, preset.label);
            assert_eq!(mesh.manifold_issue(), None, "{} / {}", spec.type_id, preset.label);
        }
    }
}
