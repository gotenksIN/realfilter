//! The nine `realfilter.*` settings of the SPA plugin, with the ranges and defaults that
//! `src/spa/aec-realfilter.c` and `include/rfdsp.h` use.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setting {
    Hpf,
    HpfHz,
    Aec,
    DelayEst,
    EchoTailMs,
    EchoFloorDb,
    Ns,
    NsFloorDb,
    GainDb,
}

pub const ALL: [Setting; 9] = [
    Setting::Hpf,
    Setting::HpfHz,
    Setting::Aec,
    Setting::DelayEst,
    Setting::EchoTailMs,
    Setting::EchoFloorDb,
    Setting::Ns,
    Setting::NsFloorDb,
    Setting::GainDb,
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Value {
    Bool(bool),
    Num(f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Switch,
    Range {
        min: f32,
        max: f32,
        step: f32,
        unit: &'static str,
    },
}

impl Setting {
    pub fn key(self) -> &'static str {
        match self {
            Setting::Hpf => "realfilter.hpf",
            Setting::HpfHz => "realfilter.hpf_hz",
            Setting::Aec => "realfilter.aec",
            Setting::DelayEst => "realfilter.delay_est",
            Setting::EchoTailMs => "realfilter.echo_tail_ms",
            Setting::EchoFloorDb => "realfilter.echo_floor_db",
            Setting::Ns => "realfilter.ns",
            Setting::NsFloorDb => "realfilter.ns_floor_db",
            Setting::GainDb => "realfilter.gain_db",
        }
    }

    pub fn from_key(key: &str) -> Option<Setting> {
        ALL.into_iter().find(|s| s.key() == key)
    }

    pub fn kind(self) -> Kind {
        let range = |min, max, step, unit| Kind::Range {
            min,
            max,
            step,
            unit,
        };
        match self {
            Setting::Hpf | Setting::Aec | Setting::DelayEst | Setting::Ns => Kind::Switch,
            Setting::HpfHz => range(20.0, 400.0, 5.0, "Hz"),
            Setting::EchoTailMs => range(20.0, 256.0, 2.0, "ms"),
            Setting::EchoFloorDb => range(-60.0, 0.0, 1.0, "dB"),
            Setting::NsFloorDb => range(-48.0, 0.0, 1.0, "dB"),
            Setting::GainDb => range(-24.0, 30.0, 0.5, "dB"),
        }
    }

    pub fn default_value(self) -> Value {
        match self {
            Setting::Hpf | Setting::Aec | Setting::DelayEst | Setting::Ns => Value::Bool(true),
            Setting::HpfHz => Value::Num(100.0),
            Setting::EchoTailMs => Value::Num(170.0),
            Setting::EchoFloorDb => Value::Num(-34.0),
            Setting::NsFloorDb => Value::Num(-18.0),
            Setting::GainDb => Value::Num(0.0),
        }
    }

    /// The value as the plugin would take it, or `None` when the plugin would ignore it.
    pub fn accept(self, value: Value) -> Option<Value> {
        match (self.kind(), value) {
            (Kind::Switch, Value::Bool(_)) => Some(value),
            (Kind::Range { min, max, .. }, Value::Num(n)) if (min..=max).contains(&n) => {
                Some(value)
            }
            _ => None,
        }
    }

    /// Parses a value written in a PipeWire config file or reported by `pw-dump`.
    pub fn parse(self, text: &str) -> Option<Value> {
        let text = text.trim().trim_matches('"');
        let value = match self.kind() {
            Kind::Switch => Value::Bool(matches!(text, "true" | "1" | "on" | "yes")),
            Kind::Range { .. } => Value::Num(text.parse().ok()?),
        };
        self.accept(value)
    }
}

impl Value {
    /// The value in SPA-JSON, as config files and `pw-cli` take it.
    pub fn to_spa(self) -> String {
        match self {
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => format!("{n:.1}"),
        }
    }

    pub fn as_bool(self) -> bool {
        matches!(self, Value::Bool(true))
    }

    pub fn as_num(self) -> f32 {
        match self {
            Value::Num(n) => n,
            Value::Bool(b) => f32::from(u8::from(b)),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Effects([Value; ALL.len()]);

impl Default for Effects {
    fn default() -> Self {
        Effects(ALL.map(Setting::default_value))
    }
}

impl Effects {
    pub fn get(&self, s: Setting) -> Value {
        self.0[s as usize]
    }

    pub fn set(&mut self, s: Setting, v: Value) {
        if let Some(v) = s.accept(v) {
            self.0[s as usize] = v;
        }
    }

    pub fn merge(&mut self, values: impl IntoIterator<Item = (Setting, Value)>) {
        for (s, v) in values {
            self.set(s, v);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Setting, Value)> + '_ {
        ALL.into_iter().map(|s| (s, self.get(s)))
    }
}
