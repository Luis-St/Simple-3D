//! Ready-made sizes and forms of the primitives, offered wherever a shape is added beside its
//! defaults. A preset only names the parameters it changes; the rest keep the registry's defaults.

mod printing;
mod shapes;

use super::*;

/// One ready-made form of a primitive.
#[derive(Debug)]
pub struct ShapePreset {
    pub label: &'static str,
    /// What it sets over the defaults.
    pub values: &'static [(&'static str, ParamValue)],
}

const fn preset(label: &'static str, values: &'static [(&'static str, ParamValue)]) -> ShapePreset {
    ShapePreset { label, values }
}

impl PrimitiveSpec {
    /// The shape's presets, without its defaults, which every list offers first.
    pub fn presets(&self) -> &'static [ShapePreset] {
        let mut all = shapes::SHAPES.iter().chain(printing::PRINTING);
        all.find(|(type_id, _)| *type_id == self.type_id).map_or(&[], |(_, presets)| presets)
    }

    /// What preset number `preset` sets over the defaults; nothing for `None`, the shape as it comes.
    pub fn preset_values(&self, preset: Option<usize>) -> &'static [(&'static str, ParamValue)] {
        preset.and_then(|index| self.presets().get(index)).map_or(&[], |preset| preset.values)
    }

    /// The parameters of a new node made from `values` over the defaults.
    pub fn params_with(&self, values: &[(&'static str, ParamValue)]) -> Params {
        let mut params = self.default_params();
        params.extend(values.iter().map(|(key, value)| (key.to_string(), *value)));
        self.hold_to_caps(&mut params);
        params
    }
}
