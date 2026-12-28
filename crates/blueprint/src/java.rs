use std::fmt;

use serde::{Deserialize, Serialize};

// an exact release, shared by world discovery, the saved build and the client cache
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize)]
#[serde(into = "i32")]
pub struct JavaVersion {
    id: &'static str,
    data: i32,
}

impl JavaVersion {
    pub const RELEASES: [Self; 19] = [
        Self::new("1.21", 3953),
        Self::new("1.21.1", 3955),
        Self::new("1.21.2", 4080),
        Self::new("1.21.3", 4082),
        Self::new("1.21.4", 4189),
        Self::new("1.21.5", 4325),
        Self::new("1.21.6", 4435),
        Self::new("1.21.7", 4438),
        Self::new("1.21.8", 4440),
        Self::new("1.21.9", 4554),
        Self::new("1.21.10", 4556),
        Self::new("1.21.11", 4671),
        Self::new("26.1", 4786),
        Self::new("26.1.1", 4788),
        Self::new("26.1.2", 4790),
        Self::new("26.2", 4903),
        Self::new("26.3", 5023),
        Self::new("26.4", 5136),
        Self::new("26.4.1", 5141),
    ];
    pub const V1_21: Self = Self::RELEASES[0];

    const fn new(id: &'static str, data: i32) -> Self {
        Self { id, data }
    }

    pub const fn data(self) -> i32 {
        self.data
    }

    pub const fn id(self) -> &'static str {
        self.id
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::RELEASES.into_iter().find(|v| v.id == id)
    }
}

impl TryFrom<i32> for JavaVersion {
    type Error = String;

    fn try_from(data: i32) -> Result<Self, Self::Error> {
        Self::RELEASES
            .into_iter()
            .find(|v| v.data == data)
            .ok_or_else(|| format!("Unsupported Java data version {data}"))
    }
}

impl From<JavaVersion> for i32 {
    fn from(version: JavaVersion) -> Self {
        version.data
    }
}

impl fmt::Display for JavaVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id)
    }
}

impl<'de> Deserialize<'de> for JavaVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::try_from(i32::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
