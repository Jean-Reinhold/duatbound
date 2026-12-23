//! Relics from the shop, chests and judgements.

use super::ids;
use crate::stats::{Mod, Stat};

ids!(
    RelicId,
    RelicDef,
    RELICS,
    [
        // Clay
        BarleyLoaf,
        BeerJug,
        ReedSandals,
        OilLamp,
        TilapiaCharm,
        OxHorn,
        DuckDecoy,
        KohlPot,
        PapyrusScrap,
        SpareBowstring,
        CopperChisel,
        NatronBowl,
        WildHoney,
        FlintKnife,
        FrogCharm,
        StubbornDonkey,
        StolenRing,
        GraveGoods,
        SwallowFeather,
        RiverReed,
        // Faience
        BlueLotus,
        GooseEgg,
        HowlingBaboon,
        VultureCollar,
        OxhideShield,
        CobraTooth,
        CoalsInYourWake,
        HareEars,
        LionTooth,
        IbisQuill,
        GraveDust,
        WeaversShuttle,
        TaxScales,
        HarvestSickle,
        BullsForeleg,
        LoyalShabti,
        BurningPitch,
        FalconHood,
        BarbedPoint,
        BindingRope,
        // Gold
        GoldenMask,
        CrookAndFlail,
        SceptreOfDominion,
        CrownUraeus,
        HeartScarab,
        ShenRing,
        MenatNecklace,
        SekhemSceptre,
        FaithfulBa,
        ObeliskShard,
        NomarchSeal,
        DoubleCrown,
        BottledStorm,
        ApepScale,
        BronzeMirror,
        KhepriBall,
        DawnIncense,
        // Divine
        Ankh,
        BookOfGates,
        HorizonStone,
        FeatherOfMaat,
        FallenStar,
        RedCrown,
        WhiteCrown,
        UnspokenName,
        // Boons
        WingsOfHorus,
        ThirstOfSekhmet,
        EmberOfRa,
        LedgerOfThoth,
        HandOfAnubis,
        HideOfSobek,
        TempestOfSet,
        MilkOfBastet,
    ]
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Clay,
    Faience,
    Gold,
    Divine,
    /// Given by the gods after a judgement. Never sold.
    Boon,
}

impl Tier {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Clay => "Clay",
            Self::Faience => "Faience",
            Self::Gold => "Gold",
            Self::Divine => "Divine",
            Self::Boon => "Boon",
        }
    }
}

/// A rule that a relic adds. Relics without one only change stats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Windfall,
    LotusSpeed,
    PoisonTouch,
    EmberStep,
    GraveBurst,
    ScrapsReturn,
    Interest,
    Harvest,
    LoyalShabti,
    LongFire,
    Snare,
    FullHealthPower,
    Dominion,
    SpitFire,
    FaithfulBa,
    StandingStorm,
    Discount,
    ExtraSlot,
    SandVeil,
    PoisonBurst,
    MirrorDarts,
    KhepriSwarm,
    SlowBarque,
    SecondLife,
    GateBonus,
    HorizonLight,
    FallenStar,
    RaiseAll,
    CarriedLight,
    ExtraLevelUp,
    BossBane,
    Tempest,
    DodgeHeals,
}

impl Power {
    pub const COUNT: usize = Self::DodgeHeals as usize + 1;

    pub const fn text(self) -> &'static str {
        match self {
            Self::Windfall => "Gives 40 gold right away.",
            Self::LotusSpeed => "A linen scrap also gives 30% Attack speed for 4 seconds.",
            Self::PoisonTouch => "1 in 4 hits poisons.",
            Self::EmberStep => "You leave fire behind you as you walk.",
            Self::GraveBurst => "1 in 6 killed enemies explodes and hurts the others.",
            Self::ScrapsReturn => "Linen scraps come back to you on their own.",
            Self::Interest => "After every hour, your gold grows by 8%, up to 25.",
            Self::Harvest => "After every hour, you get 10 gold plus 2 for each hour survived.",
            Self::LoyalShabti => "A clay servant fights beside you.",
            Self::LongFire => "Fire burns twice as long.",
            Self::Snare => "1 in 12 hits stops a normal enemy for a second.",
            Self::FullHealthPower => "You deal 20% more damage while above 80% health.",
            Self::Dominion => "Slowed enemies take 30% more damage.",
            Self::SpitFire => "A cobra on your head spits fire every 2 seconds.",
            Self::FaithfulBa => "A spirit bird attacks enemies near you.",
            Self::StandingStorm => "While you stand still, lightning strikes near you.",
            Self::Discount => "Everything in the shop costs 12% less.",
            Self::ExtraSlot => "One more weapon slot. 6 at most.",
            Self::SandVeil => "When you are hit, a blast of sand hurts and pushes enemies.",
            Self::PoisonBurst => "Poisoned enemies explode when they die and poison the others.",
            Self::MirrorDarts => "When you dodge, six darts of light fly out.",
            Self::KhepriSwarm => {
                "1 in 7 killed enemies releases a golden scarab that fights for you."
            }
            Self::SlowBarque => "The sun boat stays 60% longer.",
            Self::SecondLife => "When you die, you come back once with 60% health.",
            Self::GateBonus => "Every new hour gives you a strong random level-up.",
            Self::HorizonLight => {
                "The light of the sun boat stays on you for the first 12 seconds of every hour."
            }
            Self::FallenStar => "Every 20th kill makes a star fall on your enemies.",
            Self::RaiseAll => "Every weapon you hold goes up one rank.",
            Self::CarriedLight => "You always have half the effect of the sun boat's light.",
            Self::ExtraLevelUp => "One more level-up after every hour.",
            Self::BossBane => "You deal 25% more damage to bosses and golden enemies.",
            Self::Tempest => "Every 4 seconds, lightning strikes five enemies.",
            Self::DodgeHeals => "When you dodge, you heal 2 health.",
        }
    }
}

pub struct RelicDef {
    pub id: RelicId,
    pub name: &'static str,
    pub glyph: char,
    pub tier: Tier,
    pub price: i32,
    /// Added to the sin of the mummy.
    pub sin: i32,
    /// Copies a mummy can hold. Zero means no limit.
    pub cap: u8,
    pub mods: &'static [Mod],
    pub power: Option<Power>,
}

const fn relic(
    id: RelicId,
    name: &'static str,
    glyph: char,
    tier: Tier,
    price: i32,
    mods: &'static [Mod],
) -> RelicDef {
    RelicDef { id, name, glyph, tier, price, sin: 0, cap: 0, mods, power: None }
}

impl RelicDef {
    const fn sin(mut self, sin: i32) -> Self {
        self.sin = sin;
        self
    }

    const fn cap(mut self, cap: u8) -> Self {
        self.cap = cap;
        self
    }

    /// Powers do not stack unless the relic raises its cap afterwards.
    const fn power(mut self, power: Power) -> Self {
        self.power = Some(power);
        self.cap = 1;
        self
    }
}

use RelicId as R;
use Stat::{
    Armor, AttackSpeed, Critical, Dodge, Health, LifeSteal, Luck, Magic, Range, Regeneration,
    Speed, Strength,
};
use Tier::{Boon, Clay, Divine, Faience, Gold};

pub static RELICS: [RelicDef; 73] = [
    relic(R::BarleyLoaf, "Barley Loaf", '\u{133D0}', Clay, 13, &[(Health, 4.0)]),
    relic(
        R::BeerJug,
        "Workman's Beer",
        '\u{133CA}',
        Clay,
        13,
        &[(Strength, 7.0), (Critical, -2.0)],
    ),
    relic(R::ReedSandals, "Reed Sandals", '\u{132F8}', Clay, 13, &[(Speed, 5.0)]),
    relic(R::OilLamp, "Oil Lamp", '\u{132AE}', Clay, 12, &[(Regeneration, 4.0)]),
    relic(R::TilapiaCharm, "Tilapia Charm", '\u{1319B}', Clay, 12, &[(Luck, 9.0)]),
    relic(R::OxHorn, "Ox Horn", '\u{1310F}', Clay, 14, &[(Strength, 5.0), (Health, 2.0)]),
    relic(R::DuckDecoy, "Duck Decoy", '\u{1316D}', Clay, 14, &[(Dodge, 4.0)]),
    relic(R::KohlPot, "Pot of Kohl", '\u{13079}', Clay, 14, &[(Critical, 5.0)]),
    relic(R::PapyrusScrap, "Papyrus Scrap", '\u{133DB}', Clay, 13, &[(Magic, 8.0)]),
    relic(
        R::SpareBowstring,
        "Spare Bowstring",
        '\u{13317}',
        Clay,
        13,
        &[(Range, 6.0), (AttackSpeed, 2.0)],
    ),
    relic(R::CopperChisel, "Copper Chisel", '\u{1334A}', Clay, 14, &[(AttackSpeed, 6.0)]),
    relic(R::NatronBowl, "Bowl of Natron", '\u{133BA}', Clay, 14, &[(Armor, 2.0)]),
    relic(
        R::WildHoney,
        "Wild Honey",
        '\u{131A4}',
        Clay,
        15,
        &[(LifeSteal, 2.0), (Regeneration, 2.0)],
    ),
    relic(
        R::FlintKnife,
        "Flint Knife",
        '\u{1332A}',
        Clay,
        14,
        &[(Strength, 6.0), (Critical, 4.0), (Armor, -2.0)],
    ),
    relic(
        R::FrogCharm,
        "Frog of Heqet",
        '\u{1318F}',
        Clay,
        13,
        &[(Health, 2.0), (Regeneration, 2.0)],
    ),
    relic(
        R::StubbornDonkey,
        "Stubborn Donkey",
        '\u{130D8}',
        Clay,
        14,
        &[(Health, 5.0), (Armor, 1.0), (Speed, -3.0)],
    ),
    relic(R::StolenRing, "Stolen Ring", '\u{132E9}', Clay, 10, &[(Luck, 14.0)]).sin(1),
    relic(R::GraveGoods, "Grave Goods", '\u{132AC}', Clay, 8, &[])
        .power(Power::Windfall)
        .cap(0)
        .sin(1),
    relic(
        R::SwallowFeather,
        "Swallow Feather",
        '\u{13168}',
        Clay,
        14,
        &[(Speed, 3.0), (Dodge, 2.0)],
    ),
    relic(R::RiverReed, "River Reed", '\u{131CB}', Clay, 13, &[(Range, 4.0), (Magic, 4.0)]),
    // Faience
    relic(R::BlueLotus, "Blue Lotus", '\u{131B8}', Faience, 26, &[(Regeneration, 3.0)])
        .power(Power::LotusSpeed),
    relic(R::GooseEgg, "Egg of the Great Goose", '\u{13187}', Faience, 27, &[(Health, 10.0)]),
    relic(
        R::HowlingBaboon,
        "Howling Baboon",
        '\u{130F7}',
        Faience,
        25,
        &[(AttackSpeed, 14.0), (Armor, -3.0)],
    ),
    relic(
        R::VultureCollar,
        "Vulture Collar",
        '\u{13150}',
        Faience,
        28,
        &[(Health, 5.0), (Armor, 3.0)],
    ),
    relic(
        R::OxhideShield,
        "Oxhide Shield",
        '\u{130D2}',
        Faience,
        26,
        &[(Armor, 6.0), (Speed, -4.0)],
    ),
    relic(R::CobraTooth, "Cobra Tooth", '\u{13193}', Faience, 28, &[(Magic, 4.0)])
        .power(Power::PoisonTouch),
    relic(R::CoalsInYourWake, "Coals in Your Wake", '\u{132B8}', Faience, 27, &[(Speed, 3.0)])
        .power(Power::EmberStep),
    relic(
        R::HareEars,
        "Ears of the Hare",
        '\u{130F9}',
        Faience,
        26,
        &[(Dodge, 9.0), (Speed, 5.0), (Health, -4.0)],
    ),
    relic(R::LionTooth, "Lion's Tooth", '\u{13102}', Faience, 28, &[(Strength, 14.0)]),
    relic(R::IbisQuill, "Ibis Quill", '\u{1315C}', Faience, 28, &[(Magic, 16.0)]),
    relic(R::GraveDust, "Handful of Grave Dust", '\u{13209}', Faience, 29, &[(Luck, 5.0)])
        .power(Power::GraveBurst),
    relic(R::WeaversShuttle, "Weaver's Shuttle", '\u{132F3}', Faience, 26, &[(Health, 3.0)])
        .power(Power::ScrapsReturn),
    relic(R::TaxScales, "Tax Collector's Scales", '\u{1335D}', Faience, 22, &[])
        .power(Power::Interest)
        .sin(1),
    relic(R::HarvestSickle, "Harvest Sickle", '\u{13333}', Faience, 27, &[]).power(Power::Harvest),
    relic(
        R::BullsForeleg,
        "Bull's Foreleg",
        '\u{1312F}',
        Faience,
        24,
        &[(Health, 9.0), (Strength, 10.0)],
    )
    .sin(1),
    relic(R::LoyalShabti, "Loyal Shabti", '\u{1302D}', Faience, 30, &[])
        .power(Power::LoyalShabti)
        .cap(3),
    relic(R::BurningPitch, "Burning Pitch", '\u{133BF}', Faience, 25, &[(Magic, 7.0)])
        .power(Power::LongFire),
    relic(
        R::FalconHood,
        "Falcon's Hood",
        '\u{13143}',
        Faience,
        28,
        &[(Critical, 9.0), (Range, 5.0)],
    ),
    relic(
        R::BarbedPoint,
        "Barbed Point",
        '\u{1331F}',
        Faience,
        27,
        &[(Strength, 7.0), (LifeSteal, 3.0)],
    ),
    relic(R::BindingRope, "Binding Rope", '\u{13362}', Faience, 28, &[(Range, 4.0)])
        .power(Power::Snare),
    // Gold
    relic(R::GoldenMask, "Golden Mask", '\u{13077}', Gold, 48, &[(Health, 6.0)])
        .power(Power::FullHealthPower),
    relic(
        R::CrookAndFlail,
        "Crook and Flail",
        '\u{132FE}',
        Gold,
        46,
        &[(Strength, 16.0), (Magic, 16.0)],
    )
    .sin(1),
    relic(R::SceptreOfDominion, "Sceptre of Dominion", '\u{13300}', Gold, 47, &[(Magic, 8.0)])
        .power(Power::Dominion),
    relic(R::CrownUraeus, "Crown Cobra", '\u{13197}', Gold, 46, &[(Magic, 5.0)])
        .power(Power::SpitFire),
    relic(R::HeartScarab, "Heart Scarab", '\u{131A3}', Gold, 40, &[(Health, 5.0)]).sin(-3),
    relic(R::ShenRing, "Shen Ring", '\u{13376}', Gold, 48, &[(AttackSpeed, 16.0), (Range, 10.0)]),
    relic(
        R::MenatNecklace,
        "Menat Necklace",
        '\u{132E7}',
        Gold,
        44,
        &[(Luck, 24.0), (Health, 7.0)],
    ),
    relic(R::SekhemSceptre, "Sekhem Sceptre", '\u{13302}', Gold, 46, &[(Strength, 28.0)]).sin(1),
    relic(R::FaithfulBa, "Faithful Ba", '\u{13161}', Gold, 48, &[(Dodge, 3.0)])
        .power(Power::FaithfulBa),
    relic(R::ObeliskShard, "Obelisk Shard", '\u{13276}', Gold, 45, &[(Magic, 6.0)])
        .power(Power::StandingStorm),
    relic(R::NomarchSeal, "Merchant's Seal", '\u{132E8}', Gold, 42, &[(Luck, 6.0)])
        .power(Power::Discount)
        .cap(2),
    relic(R::DoubleCrown, "Double Crown", '\u{132D6}', Gold, 55, &[])
        .power(Power::ExtraSlot)
        .cap(2)
        .sin(2),
    relic(R::BottledStorm, "Storm in a Jug", '\u{133B8}', Gold, 44, &[(Armor, 2.0)])
        .power(Power::SandVeil),
    relic(R::ApepScale, "Scale of Apep", '\u{13199}', Gold, 42, &[(Magic, 10.0)])
        .power(Power::PoisonBurst)
        .sin(2),
    relic(R::BronzeMirror, "Bronze Mirror", '\u{131F3}', Gold, 46, &[(Dodge, 6.0)])
        .power(Power::MirrorDarts),
    relic(R::KhepriBall, "Ball of Khepri", '\u{1320D}', Gold, 47, &[(Strength, 6.0)])
        .power(Power::KhepriSwarm),
    relic(R::DawnIncense, "Incense of Dawn", '\u{132B5}', Gold, 42, &[(Regeneration, 6.0)])
        .power(Power::SlowBarque),
    // Divine
    relic(R::Ankh, "Unbroken Ankh", '\u{132F9}', Divine, 88, &[(Health, 8.0)])
        .power(Power::SecondLife),
    relic(R::BookOfGates, "Book of Gates", '\u{1327F}', Divine, 86, &[]).power(Power::GateBonus),
    relic(R::HorizonStone, "Horizon Stone", '\u{1320C}', Divine, 84, &[(AttackSpeed, 10.0)])
        .power(Power::HorizonLight),
    relic(
        R::FeatherOfMaat,
        "Feather of Ma'at",
        '\u{13184}',
        Divine,
        90,
        &[(Health, 6.0), (Strength, 10.0), (Magic, 10.0), (AttackSpeed, 8.0), (Armor, 3.0)],
    )
    .sin(-4)
    .cap(1),
    relic(R::FallenStar, "Fallen Star", '\u{131FC}', Divine, 88, &[(Magic, 15.0)])
        .power(Power::FallenStar),
    relic(
        R::RedCrown,
        "Red Crown of Set",
        '\u{132D4}',
        Divine,
        78,
        &[(Strength, 36.0), (Magic, 36.0), (AttackSpeed, 15.0), (Health, -12.0)],
    )
    .sin(3)
    .cap(1),
    relic(
        R::WhiteCrown,
        "White Crown of Osiris",
        '\u{132D1}',
        Divine,
        86,
        &[(Health, 26.0), (Armor, 8.0), (Regeneration, 10.0), (AttackSpeed, -8.0)],
    )
    .cap(1),
    relic(R::UnspokenName, "The Unspoken Name", '\u{13377}', Divine, 95, &[])
        .power(Power::RaiseAll)
        .sin(2),
    // Boons
    relic(
        R::WingsOfHorus,
        "Wings of Horus",
        '\u{13143}',
        Boon,
        60,
        &[(Range, 18.0), (Speed, 12.0), (Critical, 10.0)],
    )
    .cap(1),
    relic(
        R::ThirstOfSekhmet,
        "Thirst of Sekhmet",
        '\u{130EC}',
        Boon,
        60,
        &[(Strength, 28.0), (LifeSteal, 5.0)],
    )
    .cap(1),
    relic(R::EmberOfRa, "Ember of Ra", '\u{131F6}', Boon, 60, &[(Magic, 12.0)])
        .power(Power::CarriedLight),
    relic(R::LedgerOfThoth, "Ledger of Thoth", '\u{1315D}', Boon, 60, &[(Luck, 10.0)])
        .power(Power::ExtraLevelUp),
    relic(
        R::HandOfAnubis,
        "Hand of Anubis",
        '\u{130E2}',
        Boon,
        60,
        &[(Strength, 8.0), (Magic, 8.0)],
    )
    .power(Power::BossBane),
    relic(R::HideOfSobek, "Hide of Sobek", '\u{1318A}', Boon, 60, &[(Health, 20.0), (Armor, 7.0)])
        .cap(1),
    relic(R::TempestOfSet, "Tempest of Set", '\u{130E9}', Boon, 60, &[(Magic, 10.0)])
        .power(Power::Tempest),
    relic(R::MilkOfBastet, "Milk of Bastet", '\u{130E0}', Boon, 60, &[(Dodge, 12.0)])
        .power(Power::DodgeHeals),
];
