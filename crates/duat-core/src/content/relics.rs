//! Relics from the market, chests and judgements.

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
    LotusHaste,
    VenomTouch,
    EmberStep,
    GraveBurst,
    ScrapsReturn,
    Interest,
    Harvest,
    LoyalShabti,
    LongFire,
    Snare,
    FullLinenMight,
    Dominion,
    SpitFire,
    FaithfulBa,
    StandingStorm,
    Discount,
    ExtraStrip,
    SandVeil,
    VenomBurst,
    MirrorDarts,
    KhepriSwarm,
    SlowBarque,
    SecondLife,
    GateRite,
    HorizonLight,
    FallenStar,
    RaiseAll,
    CarriedLight,
    ExtraRite,
    BossBane,
    Tempest,
    EvadeMends,
}

impl Power {
    pub const COUNT: usize = Self::EvadeMends as usize + 1;

    pub const fn text(self) -> &'static str {
        match self {
            Self::Windfall => "Gain 40 deben at once.",
            Self::LotusHaste => "After you rewrap, gain 30% Haste for 4 seconds.",
            Self::VenomTouch => "One hit in four adds venom.",
            Self::EmberStep => "You leave fire where you walk.",
            Self::GraveBurst => "One slain foe in six bursts and hurts the others near it.",
            Self::ScrapsReturn => "Linen scraps crawl back to you.",
            Self::Interest => "Each hour pays 8% of the deben you hold, up to 25.",
            Self::Harvest => "Each hour pays 10 deben, and 2 more for every hour passed.",
            Self::LoyalShabti => "A shabti fights beside you.",
            Self::LongFire => "Fire burns twice as long.",
            Self::Snare => "One hit in twelve holds a common foe for a second.",
            Self::FullLinenMight => "Deal 20% more damage above 80% linen.",
            Self::Dominion => "Slowed and held foes take 30% more damage.",
            Self::SpitFire => "A cobra on your brow spits fire every 2 seconds.",
            Self::FaithfulBa => "Your ba flies out and tears at foes.",
            Self::StandingStorm => "While you stand still, lightning falls near you.",
            Self::Discount => "The ferryman asks 12% less.",
            Self::ExtraStrip => "One more linen strip, for one more weapon. Six at most.",
            Self::SandVeil => "When you are hurt, sand bursts from you and throws foes back.",
            Self::VenomBurst => "Foes that die with venom burst into more of it.",
            Self::MirrorDarts => "When you evade, six darts of light fly out.",
            Self::KhepriSwarm => "One slain foe in seven sends out a golden scarab.",
            Self::SlowBarque => "The barque stays 60% longer.",
            Self::SecondLife => "Once, you rise again with 60% linen. The ankh breaks.",
            Self::GateRite => "Every new hour grants a free rite of the third tier.",
            Self::HorizonLight => "For the first 12 seconds of each hour you stand in the light.",
            Self::FallenStar => "Every twentieth kill calls down a star.",
            Self::RaiseAll => "Every weapon you hold gains one rank.",
            Self::CarriedLight => "You carry half the light of the barque at all times.",
            Self::ExtraRite => "One more rite after every hour.",
            Self::BossBane => "Elites and bosses take 25% more damage from you.",
            Self::Tempest => "Every 4 seconds, lightning strikes five foes.",
            Self::EvadeMends => "Evading a hit restores 2 linen.",
        }
    }
}

pub struct RelicDef {
    pub id: RelicId,
    pub name: &'static str,
    pub glyph: char,
    pub tier: Tier,
    pub price: i32,
    /// Added to the weight of the heart.
    pub weight: i32,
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
    RelicDef { id, name, glyph, tier, price, weight: 0, cap: 0, mods, power: None }
}

impl RelicDef {
    const fn heavy(mut self, weight: i32) -> Self {
        self.weight = weight;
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
    Fortune, Grace, Haste, Heka, Keen, Linen, Mending, Might, Reach, Siphon, Stride, Ward,
};
use Tier::{Boon, Clay, Divine, Faience, Gold};

pub static RELICS: [RelicDef; 73] = [
    relic(R::BarleyLoaf, "Barley Loaf", '\u{133D0}', Clay, 13, &[(Linen, 4.0)]),
    relic(R::BeerJug, "Workman's Beer", '\u{133CA}', Clay, 13, &[(Might, 7.0), (Keen, -2.0)]),
    relic(R::ReedSandals, "Reed Sandals", '\u{132F8}', Clay, 13, &[(Stride, 5.0)]),
    relic(R::OilLamp, "Oil Lamp", '\u{132AE}', Clay, 12, &[(Mending, 4.0)]),
    relic(R::TilapiaCharm, "Tilapia Charm", '\u{1319B}', Clay, 12, &[(Fortune, 9.0)]),
    relic(R::OxHorn, "Ox Horn", '\u{1310F}', Clay, 14, &[(Might, 5.0), (Linen, 2.0)]),
    relic(R::DuckDecoy, "Duck Decoy", '\u{1316D}', Clay, 14, &[(Grace, 4.0)]),
    relic(R::KohlPot, "Pot of Kohl", '\u{13079}', Clay, 14, &[(Keen, 5.0)]),
    relic(R::PapyrusScrap, "Papyrus Scrap", '\u{133DB}', Clay, 13, &[(Heka, 8.0)]),
    relic(
        R::SpareBowstring,
        "Spare Bowstring",
        '\u{13317}',
        Clay,
        13,
        &[(Reach, 6.0), (Haste, 2.0)],
    ),
    relic(R::CopperChisel, "Copper Chisel", '\u{1334A}', Clay, 14, &[(Haste, 6.0)]),
    relic(R::NatronBowl, "Bowl of Natron", '\u{133BA}', Clay, 14, &[(Ward, 2.0)]),
    relic(R::WildHoney, "Wild Honey", '\u{131A4}', Clay, 15, &[(Siphon, 2.0), (Mending, 2.0)]),
    relic(
        R::FlintKnife,
        "Flint Knife",
        '\u{1332A}',
        Clay,
        14,
        &[(Might, 6.0), (Keen, 4.0), (Ward, -2.0)],
    ),
    relic(R::FrogCharm, "Frog of Heqet", '\u{1318F}', Clay, 13, &[(Linen, 2.0), (Mending, 2.0)]),
    relic(
        R::StubbornDonkey,
        "Stubborn Donkey",
        '\u{130D8}',
        Clay,
        14,
        &[(Linen, 5.0), (Ward, 1.0), (Stride, -3.0)],
    ),
    relic(R::StolenRing, "Stolen Ring", '\u{132E9}', Clay, 10, &[(Fortune, 14.0)]).heavy(1),
    relic(R::GraveGoods, "Grave Goods", '\u{132AC}', Clay, 8, &[])
        .power(Power::Windfall)
        .cap(0)
        .heavy(1),
    relic(
        R::SwallowFeather,
        "Swallow Feather",
        '\u{13168}',
        Clay,
        14,
        &[(Stride, 3.0), (Grace, 2.0)],
    ),
    relic(R::RiverReed, "River Reed", '\u{131CB}', Clay, 13, &[(Reach, 4.0), (Heka, 4.0)]),
    // Faience
    relic(R::BlueLotus, "Blue Lotus", '\u{131B8}', Faience, 26, &[(Mending, 3.0)])
        .power(Power::LotusHaste),
    relic(R::GooseEgg, "Egg of the Great Goose", '\u{13187}', Faience, 27, &[(Linen, 10.0)]),
    relic(
        R::HowlingBaboon,
        "Howling Baboon",
        '\u{130F7}',
        Faience,
        25,
        &[(Haste, 14.0), (Ward, -3.0)],
    ),
    relic(
        R::VultureCollar,
        "Vulture Collar",
        '\u{13150}',
        Faience,
        28,
        &[(Linen, 5.0), (Ward, 3.0)],
    ),
    relic(
        R::OxhideShield,
        "Oxhide Shield",
        '\u{130D2}',
        Faience,
        26,
        &[(Ward, 6.0), (Stride, -4.0)],
    ),
    relic(R::CobraTooth, "Cobra Tooth", '\u{13193}', Faience, 28, &[(Heka, 4.0)])
        .power(Power::VenomTouch),
    relic(R::CoalsInYourWake, "Coals in Your Wake", '\u{132B8}', Faience, 27, &[(Stride, 3.0)])
        .power(Power::EmberStep),
    relic(
        R::HareEars,
        "Ears of the Hare",
        '\u{130F9}',
        Faience,
        26,
        &[(Grace, 9.0), (Stride, 5.0), (Linen, -4.0)],
    ),
    relic(R::LionTooth, "Lion's Tooth", '\u{13102}', Faience, 28, &[(Might, 14.0)]),
    relic(R::IbisQuill, "Ibis Quill", '\u{1315C}', Faience, 28, &[(Heka, 16.0)]),
    relic(R::GraveDust, "Handful of Grave Dust", '\u{13209}', Faience, 29, &[(Fortune, 5.0)])
        .power(Power::GraveBurst),
    relic(R::WeaversShuttle, "Weaver's Shuttle", '\u{132F3}', Faience, 26, &[(Linen, 3.0)])
        .power(Power::ScrapsReturn),
    relic(R::TaxScales, "Tax Collector's Scales", '\u{1335D}', Faience, 22, &[])
        .power(Power::Interest)
        .heavy(1),
    relic(R::HarvestSickle, "Harvest Sickle", '\u{13333}', Faience, 27, &[])
        .power(Power::Harvest),
    relic(
        R::BullsForeleg,
        "Bull's Foreleg",
        '\u{1312F}',
        Faience,
        24,
        &[(Linen, 9.0), (Might, 10.0)],
    )
    .heavy(1),
    relic(R::LoyalShabti, "Loyal Shabti", '\u{1302D}', Faience, 30, &[])
        .power(Power::LoyalShabti)
        .cap(3),
    relic(R::BurningPitch, "Burning Pitch", '\u{133BF}', Faience, 25, &[(Heka, 7.0)])
        .power(Power::LongFire),
    relic(
        R::FalconHood,
        "Falcon's Hood",
        '\u{13143}',
        Faience,
        28,
        &[(Keen, 9.0), (Reach, 5.0)],
    ),
    relic(
        R::BarbedPoint,
        "Barbed Point",
        '\u{1331F}',
        Faience,
        27,
        &[(Might, 7.0), (Siphon, 3.0)],
    ),
    relic(R::BindingRope, "Binding Rope", '\u{13362}', Faience, 28, &[(Reach, 4.0)])
        .power(Power::Snare),
    // Gold
    relic(R::GoldenMask, "Golden Mask", '\u{13077}', Gold, 48, &[(Linen, 6.0)])
        .power(Power::FullLinenMight),
    relic(
        R::CrookAndFlail,
        "Crook and Flail",
        '\u{132FE}',
        Gold,
        46,
        &[(Might, 16.0), (Heka, 16.0)],
    )
    .heavy(1),
    relic(R::SceptreOfDominion, "Sceptre of Dominion", '\u{13300}', Gold, 47, &[(Heka, 8.0)])
        .power(Power::Dominion),
    relic(R::CrownUraeus, "Crown Cobra", '\u{13197}', Gold, 46, &[(Heka, 5.0)])
        .power(Power::SpitFire),
    relic(R::HeartScarab, "Heart Scarab", '\u{131A3}', Gold, 40, &[(Linen, 5.0)]).heavy(-3),
    relic(R::ShenRing, "Shen Ring", '\u{13376}', Gold, 48, &[(Haste, 16.0), (Reach, 10.0)]),
    relic(
        R::MenatNecklace,
        "Menat Necklace",
        '\u{132E7}',
        Gold,
        44,
        &[(Fortune, 24.0), (Linen, 7.0)],
    ),
    relic(R::SekhemSceptre, "Sekhem Sceptre", '\u{13302}', Gold, 46, &[(Might, 28.0)]).heavy(1),
    relic(R::FaithfulBa, "Faithful Ba", '\u{13161}', Gold, 48, &[(Grace, 3.0)])
        .power(Power::FaithfulBa),
    relic(R::ObeliskShard, "Obelisk Shard", '\u{13276}', Gold, 45, &[(Heka, 6.0)])
        .power(Power::StandingStorm),
    relic(R::NomarchSeal, "Seal of the Nomarch", '\u{132E8}', Gold, 42, &[(Fortune, 6.0)])
        .power(Power::Discount)
        .cap(2),
    relic(R::DoubleCrown, "Double Crown", '\u{132D6}', Gold, 55, &[])
        .power(Power::ExtraStrip)
        .cap(2)
        .heavy(2),
    relic(R::BottledStorm, "Storm in a Jug", '\u{133B8}', Gold, 44, &[(Ward, 2.0)])
        .power(Power::SandVeil),
    relic(R::ApepScale, "Scale of Apep", '\u{13199}', Gold, 42, &[(Heka, 10.0)])
        .power(Power::VenomBurst)
        .heavy(2),
    relic(R::BronzeMirror, "Bronze Mirror", '\u{131F3}', Gold, 46, &[(Grace, 6.0)])
        .power(Power::MirrorDarts),
    relic(R::KhepriBall, "Ball of Khepri", '\u{1320D}', Gold, 47, &[(Might, 6.0)])
        .power(Power::KhepriSwarm),
    relic(R::DawnIncense, "Incense of Dawn", '\u{132B5}', Gold, 42, &[(Mending, 6.0)])
        .power(Power::SlowBarque),
    // Divine
    relic(R::Ankh, "Unbroken Ankh", '\u{132F9}', Divine, 88, &[(Linen, 8.0)])
        .power(Power::SecondLife),
    relic(R::BookOfGates, "Book of Gates", '\u{1327F}', Divine, 86, &[]).power(Power::GateRite),
    relic(R::HorizonStone, "Horizon Stone", '\u{1320C}', Divine, 84, &[(Haste, 10.0)])
        .power(Power::HorizonLight),
    relic(
        R::FeatherOfMaat,
        "Feather of Ma'at",
        '\u{13184}',
        Divine,
        90,
        &[(Linen, 6.0), (Might, 10.0), (Heka, 10.0), (Haste, 8.0), (Ward, 3.0)],
    )
    .heavy(-4)
    .cap(1),
    relic(R::FallenStar, "Fallen Star", '\u{131FC}', Divine, 88, &[(Heka, 15.0)])
        .power(Power::FallenStar),
    relic(
        R::RedCrown,
        "Red Crown of Set",
        '\u{132D4}',
        Divine,
        78,
        &[(Might, 36.0), (Heka, 36.0), (Haste, 15.0), (Linen, -12.0)],
    )
    .heavy(3)
    .cap(1),
    relic(
        R::WhiteCrown,
        "White Crown of Osiris",
        '\u{132D1}',
        Divine,
        86,
        &[(Linen, 26.0), (Ward, 8.0), (Mending, 10.0), (Haste, -8.0)],
    )
    .cap(1),
    relic(R::UnspokenName, "The Unspoken Name", '\u{13377}', Divine, 95, &[])
        .power(Power::RaiseAll)
        .heavy(2),
    // Boons
    relic(
        R::WingsOfHorus,
        "Wings of Horus",
        '\u{13143}',
        Boon,
        60,
        &[(Reach, 18.0), (Stride, 12.0), (Keen, 10.0)],
    )
    .cap(1),
    relic(
        R::ThirstOfSekhmet,
        "Thirst of Sekhmet",
        '\u{130EC}',
        Boon,
        60,
        &[(Might, 28.0), (Siphon, 5.0)],
    )
    .cap(1),
    relic(R::EmberOfRa, "Ember of Ra", '\u{131F6}', Boon, 60, &[(Heka, 12.0)])
        .power(Power::CarriedLight),
    relic(R::LedgerOfThoth, "Ledger of Thoth", '\u{1315D}', Boon, 60, &[(Fortune, 10.0)])
        .power(Power::ExtraRite),
    relic(R::HandOfAnubis, "Hand of Anubis", '\u{130E2}', Boon, 60, &[(Might, 8.0), (Heka, 8.0)])
        .power(Power::BossBane),
    relic(R::HideOfSobek, "Hide of Sobek", '\u{1318A}', Boon, 60, &[(Linen, 20.0), (Ward, 7.0)])
        .cap(1),
    relic(R::TempestOfSet, "Tempest of Set", '\u{130E9}', Boon, 60, &[(Heka, 10.0)])
        .power(Power::Tempest),
    relic(R::MilkOfBastet, "Milk of Bastet", '\u{130E0}', Boon, 60, &[(Grace, 12.0)])
        .power(Power::EvadeMends),
];
