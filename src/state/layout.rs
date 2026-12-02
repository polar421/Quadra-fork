use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Quadra,
    Bootstrapper,
    Modern,
}

impl Layout {
    pub const ALL: [Self; 3] = [Self::Quadra, Self::Bootstrapper, Self::Modern];
}

#[cfg(test)]
mod tests {
    use super::Layout;

    #[test]
    fn every_layout_has_a_stable_identifier() {
        assert_eq!(
            Layout::ALL,
            [Layout::Quadra, Layout::Bootstrapper, Layout::Modern]
        );
        assert_eq!(Layout::default(), Layout::Quadra);
    }

    #[derive(serde::Deserialize)]
    struct Stored {
        layout: Layout,
    }

    #[test]
    fn layouts_have_stable_serde_names() {
        assert_eq!(
            toml::from_str::<Stored>("layout = \"quadra\"")
                .unwrap()
                .layout,
            Layout::Quadra
        );
        assert_eq!(
            toml::from_str::<Stored>("layout = \"bootstrapper\"")
                .unwrap()
                .layout,
            Layout::Bootstrapper
        );
        assert_eq!(
            toml::from_str::<Stored>("layout = \"modern\"")
                .unwrap()
                .layout,
            Layout::Modern
        );
        assert!(toml::from_str::<Stored>("layout = \"neon\"").is_err());
    }
}
