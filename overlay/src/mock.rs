pub struct ServerAvatar {
    pub initials: &'static str,
    pub color: u32,
}

pub struct ServerCard {
    pub avatars: &'static [ServerAvatar],
    pub extra: u32,
    pub players: u32,
    pub max_players: u32,
    pub performance: u32,
    pub ping: &'static str,
    pub version: &'static str,
}

pub struct Badge {
    pub id: u64,
    pub name: &'static str,
    pub description: &'static str,
    pub rarity: &'static str,
    pub earned: &'static str,
    pub total: &'static str,
    pub earned_on: Option<&'static str>,
    pub color: u32,
}

pub struct GameTile {
    pub name: &'static str,
    pub playing: &'static str,
    pub color: u32,
    pub favorite: bool,
    pub id: u64,
}

pub const PLAYER_NAME: &str = "Xaurchark";
pub const PLAYER_HANDLE: &str = "@Xaurchark";
pub const PLACE_NAME: &str = "Ajujutsu Shenanigans";
pub const PLACE_ID: u64 = 9_391_468_976;
pub const SESSION_TIME: &str = "4:56";
pub const SERVER_TIME: &str = "7:14";
pub const PRIVATE_SERVER_REGION: &str = "São Paulo, Brazil";
pub const PRIVATE_SERVER_INSTANCE: &str = "9e4f5a36-b09d-44b7-b7a0-2c5";
pub const PRIVATE_SERVER_UPTIME: &str = "7 minutes";
pub const TOTAL_PUBLIC_SERVERS: u32 = 281;

pub const SERVER_AVATARS: [ServerAvatar; 8] = [
    ServerAvatar {
        initials: "AK",
        color: 0x4C6EF5,
    },
    ServerAvatar {
        initials: "MM",
        color: 0xE8590C,
    },
    ServerAvatar {
        initials: "SR",
        color: 0x2F9E44,
    },
    ServerAvatar {
        initials: "JD",
        color: 0x9C36B5,
    },
    ServerAvatar {
        initials: "NP",
        color: 0xC2255C,
    },
    ServerAvatar {
        initials: "TS",
        color: 0x1098AD,
    },
    ServerAvatar {
        initials: "LV",
        color: 0xB08968,
    },
    ServerAvatar {
        initials: "RB",
        color: 0x5F3DC4,
    },
];

pub const SERVERS: [ServerCard; 4] = [
    ServerCard {
        avatars: &[
            ServerAvatar {
                initials: "AK",
                color: 0x4C6EF5,
            },
            ServerAvatar {
                initials: "MM",
                color: 0xE8590C,
            },
            ServerAvatar {
                initials: "SR",
                color: 0x2F9E44,
            },
            ServerAvatar {
                initials: "JD",
                color: 0x9C36B5,
            },
            ServerAvatar {
                initials: "NP",
                color: 0xC2255C,
            },
            ServerAvatar {
                initials: "TS",
                color: 0x1098AD,
            },
            ServerAvatar {
                initials: "LV",
                color: 0xB08968,
            },
        ],
        extra: 18,
        players: 23,
        max_players: 25,
        performance: 100,
        ping: "13h 26m 5s",
        version: "3667",
    },
    ServerCard {
        avatars: &[
            ServerAvatar {
                initials: "MM",
                color: 0xE8590C,
            },
            ServerAvatar {
                initials: "SR",
                color: 0x2F9E44,
            },
            ServerAvatar {
                initials: "JD",
                color: 0x9C36B5,
            },
            ServerAvatar {
                initials: "NP",
                color: 0xC2255C,
            },
            ServerAvatar {
                initials: "TS",
                color: 0x1098AD,
            },
            ServerAvatar {
                initials: "LV",
                color: 0xB08968,
            },
            ServerAvatar {
                initials: "RB",
                color: 0x5F3DC4,
            },
        ],
        extra: 18,
        players: 23,
        max_players: 25,
        performance: 93,
        ping: "3h 14m 53s",
        version: "3667",
    },
    ServerCard {
        avatars: &[
            ServerAvatar {
                initials: "SR",
                color: 0x2F9E44,
            },
            ServerAvatar {
                initials: "JD",
                color: 0x9C36B5,
            },
            ServerAvatar {
                initials: "NP",
                color: 0xC2255C,
            },
            ServerAvatar {
                initials: "TS",
                color: 0x1098AD,
            },
            ServerAvatar {
                initials: "LV",
                color: 0xB08968,
            },
            ServerAvatar {
                initials: "RB",
                color: 0x5F3DC4,
            },
            ServerAvatar {
                initials: "AK",
                color: 0x4C6EF5,
            },
        ],
        extra: 17,
        players: 22,
        max_players: 25,
        performance: 100,
        ping: "1d 3h 59m 58s",
        version: "3667",
    },
    ServerCard {
        avatars: &[
            ServerAvatar {
                initials: "JD",
                color: 0x9C36B5,
            },
            ServerAvatar {
                initials: "NP",
                color: 0xC2255C,
            },
            ServerAvatar {
                initials: "TS",
                color: 0x1098AD,
            },
            ServerAvatar {
                initials: "LV",
                color: 0xB08968,
            },
            ServerAvatar {
                initials: "RB",
                color: 0x5F3DC4,
            },
            ServerAvatar {
                initials: "AK",
                color: 0x4C6EF5,
            },
            ServerAvatar {
                initials: "MM",
                color: 0xE8590C,
            },
        ],
        extra: 9,
        players: 18,
        max_players: 25,
        performance: 71,
        ping: "48m 12s",
        version: "3667",
    },
];

pub const BADGES: [Badge; 4] = [
    Badge {
        id: 2_896_779_257_883_034,
        name: "Trophy Shenanigans",
        description: "Earned by completing the Meda-TI' combat quest'",
        rarity: "0.00%",
        earned: "Today",
        total: "17,336",
        earned_on: None,
        color: 0xB98A3C,
    },
    Badge {
        id: 1_191_883_690_827_120,
        name: "Bouquet Shenanigans",
        description: "Earned by completing the Meda-TI' world quest'",
        rarity: "0.00%",
        earned: "Today",
        total: "17,833",
        earned_on: None,
        color: 0x7A5AB8,
    },
    Badge {
        id: 330_081_940_778_952,
        name: "Your First Kill",
        description: "Get your first kill in Ajujutsu Shenanigans",
        rarity: "2.0%",
        earned: "Today",
        total: "24,844,845",
        earned_on: Some("4/10/2026"),
        color: 0x2F7D9E,
    },
    Badge {
        id: 3_237_869_400_632_590,
        name: "FILE 0 DELETED",
        description: "Now, we have reached the absolute. There is nothing left for us here.",
        rarity: "0.00%",
        earned: "Today",
        total: "1,694,803",
        earned_on: Some("3/26/2026"),
        color: 0xB8B8B8,
    },
];

pub const GAMES: [GameTile; 10] = [
    GameTile {
        name: "Strikeborn [EARLY ACCESS]",
        playing: "25 playing",
        color: 0x8A6A2F,
        favorite: false,
        id: 0,
    },
    GameTile {
        name: "Overworld",
        playing: "104 playing",
        color: 0x2F6C46,
        favorite: true,
        id: 119_364_915_719_874,
    },
    GameTile {
        name: "The Weight of Brass",
        playing: "3 playing",
        color: 0x6E5A2E,
        favorite: false,
        id: 137_745_692_838_061,
    },
    GameTile {
        name: "[В7] Five Nights at Freddy's",
        playing: "1 playing",
        color: 0x4A2A2E,
        favorite: false,
        id: 15_599_445_904,
    },
    GameTile {
        name: "[СН] Broken Delta",
        playing: "0 playing",
        color: 0x2C3D2E,
        favorite: false,
        id: 0,
    },
    GameTile {
        name: "[NEW MAP] Ajujutsu VR",
        playing: "27 playing",
        color: 0x9AA0A6,
        favorite: true,
        id: 9_391_468_976,
    },
    GameTile {
        name: "VOXEL DESTRUCT 2",
        playing: "1290 playing",
        color: 0x2B2B33,
        favorite: false,
        id: 17_070_462_969,
    },
    GameTile {
        name: "zzzzzzzzzzzzzzzzzzz",
        playing: "354 playing",
        color: 0x71804A,
        favorite: false,
        id: 0,
    },
    GameTile {
        name: "[ADCEX] A Block's Journey",
        playing: "22 playing",
        color: 0x5A6FA8,
        favorite: false,
        id: 110_541_442_509_291,
    },
    GameTile {
        name: "Chainsoul",
        playing: "12 playing",
        color: 0x6B3D33,
        favorite: false,
        id: 139_215_273_714_191,
    },
];

pub const RECENT_GAMES: [(&str, &str, &str); 3] = [
    ("Ajujutsu Shenanigans", "Session 4:56", "Private server"),
    ("Chainsoul", "Yesterday", "Public server"),
    ("The Weight of Brass", "2 days ago", "Public server"),
];

pub const PRIVACY_OPTIONS: [(&str, bool); 6] = [
    ("Everyone", true),
    ("Friends, followers & following", false),
    ("Friends & following", false),
    ("Friends", false),
    ("Trusted friends", false),
    ("No one", false),
];
