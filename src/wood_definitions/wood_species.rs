use bevy::prelude::*;

// Wood species enum - represents different types of wood
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WoodSpecies {
    WhiteOak,
    RedOak,
    Maple,
    Pine,
    Walnut,
    Cherry,
    Ash,
    Birch,
    Mahogany,
    Teak,
    Poplar,
    Cedar,
    Hickory,
    Alder,
    Beech,
    Sapele,
    Padauk,
    Wenge,
    Zebrawood,
    Rosewood,
}

/// Hardness rating for workability
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hardness {
    Soft,       // Easy to work with hand tools
    Medium,     // Moderate difficulty
    Hard,       // Challenging, requires sharp tools
    VeryHard,   // Very difficult, power tools recommended
}

/// Grain pattern type
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GrainPattern {
    Straight,
    Interlocked,
    Wavy,
    Irregular,
}

/// Beginner-friendliness difficulty rating
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Difficulty {
    Easy,    // Forgiving, good for beginners
    Medium,  // Moderate challenges, some experience helpful
    Hard,    // Challenging, requires experience and care
}

/// Physical and mechanical properties of wood
#[derive(Debug, Clone, Copy)]
pub struct WoodProperties {
    pub janka_hardness: f32,        // Janka hardness in lbf
    pub density: f32,                // Density in lb/ft³
    pub grain_pattern: GrainPattern,
    pub workability: Hardness,
    pub cost_per_bf: f32,           // Approximate cost per board foot in USD
    pub shrinkage_radial: f32,      // Radial shrinkage percentage
    pub shrinkage_tangential: f32,  // Tangential shrinkage percentage
    pub beginner_friendly: Difficulty,  // Overall beginner-friendliness rating
}


impl WoodSpecies {
    // Returns the display name for UI
    pub fn name(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "White Oak",
            WoodSpecies::RedOak => "Red Oak",
            WoodSpecies::Maple => "Maple",
            WoodSpecies::Pine => "Pine",
            WoodSpecies::Walnut => "Walnut",
            WoodSpecies::Cherry => "Cherry",
            WoodSpecies::Ash => "Ash",
            WoodSpecies::Birch => "Birch",
            WoodSpecies::Mahogany => "Mahogany",
            WoodSpecies::Teak => "Teak",
            WoodSpecies::Poplar => "Poplar",
            WoodSpecies::Cedar => "Cedar",
            WoodSpecies::Hickory => "Hickory",
            WoodSpecies::Alder => "Alder",
            WoodSpecies::Beech => "Beech",
            WoodSpecies::Sapele => "Sapele",
            WoodSpecies::Padauk => "Padauk",
            WoodSpecies::Wenge => "Wenge",
            WoodSpecies::Zebrawood => "Zebrawood",
            WoodSpecies::Rosewood => "Rosewood",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            WoodSpecies::WhiteOak => Color::srgb(0.76, 0.6, 0.42),
            WoodSpecies::RedOak => Color::srgb(0.7, 0.5, 0.38),
            WoodSpecies::Maple => Color::srgb(0.95, 0.87, 0.69),
            WoodSpecies::Pine => Color::srgb(0.85, 0.7, 0.45),
            WoodSpecies::Walnut => Color::srgb(0.4, 0.26, 0.13),
            WoodSpecies::Cherry => Color::srgb(0.73, 0.36, 0.28),
            WoodSpecies::Ash => Color::srgb(0.88, 0.77, 0.58),
            WoodSpecies::Birch => Color::srgb(0.96, 0.91, 0.73),
            WoodSpecies::Mahogany => Color::srgb(0.63, 0.32, 0.18),
            WoodSpecies::Teak => Color::srgb(0.71, 0.55, 0.29),
            WoodSpecies::Poplar => Color::srgb(0.82, 0.73, 0.51),
            WoodSpecies::Cedar => Color::srgb(0.76, 0.47, 0.35),
            WoodSpecies::Hickory => Color::srgb(0.78, 0.62, 0.44),
            WoodSpecies::Alder => Color::srgb(0.85, 0.64, 0.45),
            WoodSpecies::Beech => Color::srgb(0.93, 0.83, 0.67),
            WoodSpecies::Sapele => Color::srgb(0.65, 0.38, 0.24),
            WoodSpecies::Padauk => Color::srgb(0.82, 0.25, 0.15),
            WoodSpecies::Wenge => Color::srgb(0.25, 0.15, 0.08),
            WoodSpecies::Zebrawood => Color::srgb(0.88, 0.75, 0.52),
            WoodSpecies::Rosewood => Color::srgb(0.45, 0.22, 0.18),
        }
    }

    pub fn material_with_texture(&self, texture: Handle<Image>) -> StandardMaterial {
        StandardMaterial {
            base_color: self.color(),
            base_color_texture: Some(texture),
            perceptual_roughness: 0.9,
            metallic: 0.0,
            reflectance: 0.1,
            ..default()
        }
    }

    pub fn grain_params(&self) -> (f32, f32) {
        match self {
            WoodSpecies::WhiteOak => (0.3, 0.6),
            WoodSpecies::RedOak => (0.3, 0.7),
            WoodSpecies::Maple => (0.5, 0.3),
            WoodSpecies::Pine => (0.4, 0.5),
            WoodSpecies::Walnut => (0.35, 0.55),
            WoodSpecies::Cherry => (0.45, 0.4),
            WoodSpecies::Ash => (0.3, 0.65),
            WoodSpecies::Birch => (0.5, 0.35),
            WoodSpecies::Mahogany => (0.4, 0.45),
            WoodSpecies::Teak => (0.35, 0.5),
            WoodSpecies::Poplar => (0.55, 0.25),
            WoodSpecies::Cedar => (0.4, 0.4),
            WoodSpecies::Hickory => (0.3, 0.7),
            WoodSpecies::Alder => (0.5, 0.3),
            WoodSpecies::Beech => (0.5, 0.35),
            WoodSpecies::Sapele => (0.25, 0.75),
            WoodSpecies::Padauk => (0.4, 0.5),
            WoodSpecies::Wenge => (0.35, 0.6),
            WoodSpecies::Zebrawood => (0.2, 0.85),
            WoodSpecies::Rosewood => (0.3, 0.65),
        }
    }

    pub fn all() -> [WoodSpecies; 20] {
        [
            WoodSpecies::WhiteOak,
            WoodSpecies::RedOak,
            WoodSpecies::Maple,
            WoodSpecies::Pine,
            WoodSpecies::Walnut,
            WoodSpecies::Cherry,
            WoodSpecies::Ash,
            WoodSpecies::Birch,
            WoodSpecies::Mahogany,
            WoodSpecies::Teak,
            WoodSpecies::Poplar,
            WoodSpecies::Cedar,
            WoodSpecies::Hickory,
            WoodSpecies::Alder,
            WoodSpecies::Beech,
            WoodSpecies::Sapele,
            WoodSpecies::Padauk,
            WoodSpecies::Wenge,
            WoodSpecies::Zebrawood,
            WoodSpecies::Rosewood,
        ]
    }

    /// Returns detailed properties of this wood species
    pub fn properties(&self) -> WoodProperties {
        match self {
            WoodSpecies::WhiteOak => WoodProperties {
                janka_hardness: 1360.0,
                density: 47.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 8.50,
                shrinkage_radial: 5.6,
                shrinkage_tangential: 10.5,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::RedOak => WoodProperties {
                janka_hardness: 1290.0,
                density: 44.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 6.50,
                shrinkage_radial: 4.0,
                shrinkage_tangential: 8.6,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::Maple => WoodProperties {
                janka_hardness: 1450.0,
                density: 44.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Hard,
                cost_per_bf: 7.00,
                shrinkage_radial: 4.8,
                shrinkage_tangential: 9.9,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Pine => WoodProperties {
                janka_hardness: 690.0,
                density: 35.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Soft,
                cost_per_bf: 3.50,
                shrinkage_radial: 3.6,
                shrinkage_tangential: 6.1,
                beginner_friendly: Difficulty::Easy,
            },
            WoodSpecies::Walnut => WoodProperties {
                janka_hardness: 1010.0,
                density: 38.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 12.00,
                shrinkage_radial: 5.5,
                shrinkage_tangential: 7.8,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::Cherry => WoodProperties {
                janka_hardness: 995.0,
                density: 35.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 9.00,
                shrinkage_radial: 3.7,
                shrinkage_tangential: 7.1,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::Ash => WoodProperties {
                janka_hardness: 1320.0,
                density: 42.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 7.50,
                shrinkage_radial: 4.9,
                shrinkage_tangential: 7.8,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::Birch => WoodProperties {
                janka_hardness: 1260.0,
                density: 43.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 5.50,
                shrinkage_radial: 6.3,
                shrinkage_tangential: 9.5,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::Mahogany => WoodProperties {
                janka_hardness: 800.0,
                density: 37.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Soft,
                cost_per_bf: 16.00,
                shrinkage_radial: 3.0,
                shrinkage_tangential: 4.1,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Teak => WoodProperties {
                janka_hardness: 1070.0,
                density: 41.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 28.00,
                shrinkage_radial: 2.5,
                shrinkage_tangential: 5.8,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Poplar => WoodProperties {
                janka_hardness: 540.0,
                density: 28.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Soft,
                cost_per_bf: 4.00,
                shrinkage_radial: 4.6,
                shrinkage_tangential: 8.2,
                beginner_friendly: Difficulty::Easy,
            },
            WoodSpecies::Cedar => WoodProperties {
                janka_hardness: 580.0,
                density: 23.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Soft,
                cost_per_bf: 5.00,
                shrinkage_radial: 2.4,
                shrinkage_tangential: 4.8,
                beginner_friendly: Difficulty::Easy,
            },
            WoodSpecies::Hickory => WoodProperties {
                janka_hardness: 1820.0,
                density: 51.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Hard,
                cost_per_bf: 8.00,
                shrinkage_radial: 7.0,
                shrinkage_tangential: 11.0,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Alder => WoodProperties {
                janka_hardness: 590.0,
                density: 28.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Soft,
                cost_per_bf: 4.50,
                shrinkage_radial: 4.4,
                shrinkage_tangential: 7.3,
                beginner_friendly: Difficulty::Easy,
            },
            WoodSpecies::Beech => WoodProperties {
                janka_hardness: 1300.0,
                density: 45.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Medium,
                cost_per_bf: 6.00,
                shrinkage_radial: 5.5,
                shrinkage_tangential: 11.9,
                beginner_friendly: Difficulty::Medium,
            },
            WoodSpecies::Sapele => WoodProperties {
                janka_hardness: 1410.0,
                density: 42.0,
                grain_pattern: GrainPattern::Interlocked,
                workability: Hardness::Medium,
                cost_per_bf: 11.00,
                shrinkage_radial: 4.8,
                shrinkage_tangential: 7.2,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Padauk => WoodProperties {
                janka_hardness: 1725.0,
                density: 48.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Hard,
                cost_per_bf: 14.00,
                shrinkage_radial: 3.8,
                shrinkage_tangential: 6.0,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Wenge => WoodProperties {
                janka_hardness: 1630.0,
                density: 54.0,
                grain_pattern: GrainPattern::Straight,
                workability: Hardness::Hard,
                cost_per_bf: 22.00,
                shrinkage_radial: 3.8,
                shrinkage_tangential: 6.6,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Zebrawood => WoodProperties {
                janka_hardness: 1575.0,
                density: 50.0,
                grain_pattern: GrainPattern::Wavy,
                workability: Hardness::Hard,
                cost_per_bf: 18.00,
                shrinkage_radial: 4.6,
                shrinkage_tangential: 6.6,
                beginner_friendly: Difficulty::Hard,
            },
            WoodSpecies::Rosewood => WoodProperties {
                janka_hardness: 1780.0,
                density: 52.0,
                grain_pattern: GrainPattern::Interlocked,
                workability: Hardness::Hard,
                cost_per_bf: 35.00,
                shrinkage_radial: 2.9,
                shrinkage_tangential: 4.6,
                beginner_friendly: Difficulty::Hard,
            },
        }
    }

    /// Returns the scientific name
    pub fn scientific_name(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "Quercus alba",
            WoodSpecies::RedOak => "Quercus rubra",
            WoodSpecies::Maple => "Acer saccharum",
            WoodSpecies::Pine => "Pinus strobus",
            WoodSpecies::Walnut => "Juglans nigra",
            WoodSpecies::Cherry => "Prunus serotina",
            WoodSpecies::Ash => "Fraxinus americana",
            WoodSpecies::Birch => "Betula alleghaniensis",
            WoodSpecies::Mahogany => "Swietenia macrophylla",
            WoodSpecies::Teak => "Tectona grandis",
            WoodSpecies::Poplar => "Liriodendron tulipifera",
            WoodSpecies::Cedar => "Thuja plicata",
            WoodSpecies::Hickory => "Carya ovata",
            WoodSpecies::Alder => "Alnus rubra",
            WoodSpecies::Beech => "Fagus grandifolia",
            WoodSpecies::Sapele => "Entandrophragma cylindricum",
            WoodSpecies::Padauk => "Pterocarpus soyauxii",
            WoodSpecies::Wenge => "Millettia laurentii",
            WoodSpecies::Zebrawood => "Microberlinia brazzavillensis",
            WoodSpecies::Rosewood => "Dalbergia latifolia",
        }
    }

    /// Calculate weight of a board in pounds
    pub fn board_weight(&self, length: f32, width: f32, thickness: f32) -> f32 {
        let volume_cubic_feet = (length * width * thickness) / 1728.0; // Convert cubic inches to cubic feet
        volume_cubic_feet * self.properties().density
    }

    /// Calculate the cost for a board
    pub fn board_cost(&self, length: f32, width: f32, thickness: f32) -> f32 {
        let board_feet = (length * width * thickness) / 144.0;
        board_feet * self.properties().cost_per_bf
    }

    /// Returns a quick description of the wood species
    pub fn quick_description(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "A classic American hardwood prized for furniture and cabinetry. White oak has a beautiful grain and excellent durability.",
            WoodSpecies::RedOak => "The most common hardwood in North America, widely available and affordable. Features prominent grain with a pinkish tone.",
            WoodSpecies::Maple => "Dense, light-colored hardwood with a fine, even texture. Hard maple is prized for its durability and clean appearance.",
            WoodSpecies::Pine => "Softwood that's affordable, widely available, and easy to work. Great for learning woodworking basics.",
            WoodSpecies::Walnut => "Premium dark hardwood with rich chocolate brown color. Highly sought after for fine furniture and woodworking.",
            WoodSpecies::Cherry => "Beautiful hardwood that darkens to a rich reddish-brown with age and light exposure. Excellent for fine furniture.",
            WoodSpecies::Ash => "Strong, shock-resistant hardwood with prominent grain similar to oak. Traditional choice for tool handles.",
            WoodSpecies::Birch => "Light-colored hardwood often used as a maple substitute. Good strength and machines well.",
            WoodSpecies::Mahogany => "Classic premium wood with straight grain and excellent workability. Traditional choice for fine furniture.",
            WoodSpecies::Teak => "Premium hardwood with exceptional weather resistance due to natural oils. The gold standard for outdoor furniture.",
            WoodSpecies::Poplar => "Inexpensive hardwood that's actually quite soft. The utility player of hardwoods - great for painted projects.",
            WoodSpecies::Cedar => "Aromatic softwood that's naturally rot and insect resistant. Lightweight with distinctive smell.",
            WoodSpecies::Hickory => "Extremely hard and tough - the hardest domestic hardwood. Legendary for strength and shock resistance.",
            WoodSpecies::Alder => "Soft hardwood that's easy to work and takes paint and stain well. Popular for painted cabinets.",
            WoodSpecies::Beech => "Hard, strong wood with a fine, even texture. Common in European furniture and excellent for bending.",
            WoodSpecies::Sapele => "African wood similar to mahogany with beautiful ribbon-stripe figure. Sustainable mahogany alternative.",
            WoodSpecies::Padauk => "Striking orange-red African wood that darkens to burgundy over time. Very hard and stable.",
            WoodSpecies::Wenge => "Very dark African wood with black streaks. Extremely hard and heavy with striking appearance.",
            WoodSpecies::Zebrawood => "Striking wood with bold dark stripes on light background. Makes dramatic visual statements.",
            WoodSpecies::Rosewood => "Premium exotic wood with dark color and fragrant smell. Highly prized for fine woodworking.",
        }
    }

    /// Returns beginner-friendliness rating
    pub fn beginner_friendly(&self) -> Difficulty {
        self.properties().beginner_friendly
    }

    /// Returns detailed working characteristics
    pub fn working_characteristics(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "Medium - Machines well but requires sharp tools due to hardness.",
            WoodSpecies::RedOak => "Medium - Easy to work with, machines and finishes well.",
            WoodSpecies::Maple => "Hard - Dense wood requires sharp tools and slower feed rates. Can burn easily when machining.",
            WoodSpecies::Pine => "Easy - Very forgiving for beginners, cuts and shapes easily.",
            WoodSpecies::Walnut => "Medium - Machines beautifully and takes finish exceptionally well. A joy to work with.",
            WoodSpecies::Cherry => "Medium - Machines well but can burn when routing. Relatively easy to work.",
            WoodSpecies::Ash => "Medium - Works well with both hand and power tools.",
            WoodSpecies::Birch => "Medium - Generally easy to work but can chip when cutting against the grain.",
            WoodSpecies::Mahogany => "Easy - One of the easiest hardwoods to work. Machines, glues, and finishes beautifully.",
            WoodSpecies::Teak => "Medium - Natural oils can clog sandpaper and dull tools faster. Blunts cutting edges.",
            WoodSpecies::Poplar => "Easy - Very easy to work with hand and power tools. Excellent for beginners.",
            WoodSpecies::Cedar => "Easy - Soft and easy to work but can be brittle. Hand tools work great.",
            WoodSpecies::Hickory => "Hard - Very challenging to work. Requires sharp tools, slow feed rates, and patience.",
            WoodSpecies::Alder => "Easy - Very user-friendly, machines and sands easily. Great for beginners.",
            WoodSpecies::Beech => "Medium - Machines well but can be difficult to work with hand tools due to hardness.",
            WoodSpecies::Sapele => "Medium-Hard - Interlocked grain can cause tearout. Requires sharp tools and careful planing.",
            WoodSpecies::Padauk => "Medium-Hard - Dense wood that dulls tools. Color bleeds into other woods - be careful.",
            WoodSpecies::Wenge => "Hard - Very dense, dulls tools quickly. Splinters are notorious for causing infections.",
            WoodSpecies::Zebrawood => "Hard - Interlocked wavy grain is very difficult to plane. Requires sharp tools and patience.",
            WoodSpecies::Rosewood => "Medium-Hard - Oily wood that can clog sandpaper. Interlocked grain requires care.",
        }
    }

    /// Returns finishing characteristics and recommendations
    pub fn finishing_characteristics(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "Takes stain and finish well. Open grain benefits from grain filler for smooth finish. Natural tannic acid adds warmth to oil finishes.",
            WoodSpecies::RedOak => "Accepts stain readily but very porous grain requires grain filler for smooth surfaces. Finishes well with all types of finish.",
            WoodSpecies::Maple => "Difficult to stain evenly due to blotching. Always use wood conditioner before staining. Excellent for clear finishes and natural look.",
            WoodSpecies::Pine => "Absorbs stain unevenly due to varying density between growth rings. Pre-seal or use gel stain for best results. Takes paint excellently.",
            WoodSpecies::Walnut => "One of the best woods for finishing. Natural color is beautiful, often finished with just oil or clear coat. Stains evenly if desired.",
            WoodSpecies::Cherry => "Beautiful natural color deepens with age - often finished with clear coat only. Can be stained but unnecessary. Susceptible to blotching.",
            WoodSpecies::Ash => "Similar to oak - open grain benefits from filler. Stains well and accepts all finishes. Light color can be stained to resemble oak.",
            WoodSpecies::Birch => "Prone to blotching when stained - use wood conditioner. Often used as maple substitute. Takes clear finishes and paint very well.",
            WoodSpecies::Mahogany => "Exceptional finishing wood. Accepts stain evenly, glues perfectly, and finishes beautifully. Often finished natural to show grain.",
            WoodSpecies::Teak => "Natural oils complicate finishing. Clean thoroughly before gluing or finishing. Often left natural or with oil finish. Avoid polyurethane.",
            WoodSpecies::Poplar => "Inconsistent color makes staining difficult - best for paint. Absorbs paint evenly. If staining, use heavy conditioner or gel stain.",
            WoodSpecies::Cedar => "Aromatic oils can interfere with finishes. Often left natural or with light oil. Takes stain poorly. Excellent for natural weathered look.",
            WoodSpecies::Hickory => "Can have dramatic color variation from sapwood to heartwood. Accepts stain well but finish may be uneven. Grain filler recommended.",
            WoodSpecies::Alder => "Finishes beautifully - one of the best for staining. Even grain accepts stain uniformly. Excellent for painted finishes.",
            WoodSpecies::Beech => "Fine grain finishes smoothly without filler. Can be stained to resemble cherry or mahogany. Takes all finishes well.",
            WoodSpecies::Sapele => "Beautiful ribbon grain shows best with clear finish. Interlocked grain can be tricky - apply finish across grain. Accepts oil finishes well.",
            WoodSpecies::Padauk => "Vivid color needs no stain. Use clear finish to preserve color. Color will darken regardless of finish. Oil brings out chatoyance.",
            WoodSpecies::Wenge => "Very dark natural color needs no stain. Grain filler recommended for pores. Oil finish enhances dramatic grain. Difficult to glue due to oils.",
            WoodSpecies::Zebrawood => "Distinctive pattern shows best with clear finish. Difficult to sand evenly due to changing grain. Grain filler essential for smooth finish.",
            WoodSpecies::Rosewood => "Oily surface can resist finish - clean thoroughly. Natural beauty needs only clear coat. Oil finish enhances color and figure. Difficult to glue.",
        }
    }

    /// Returns availability and sourcing information
    pub fn availability(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "Widely available throughout North America. Found at most lumber yards. Sustainable and renewable. Moderate pricing ($8-10/bf).",
            WoodSpecies::RedOak => "Extremely common and readily available. Found at virtually all lumber yards and big box stores. Very sustainable. Budget-friendly ($5-8/bf).",
            WoodSpecies::Maple => "Very common, especially in northern regions. Widely available at lumber yards. Sustainable domestic source. Moderate pricing ($6-9/bf).",
            WoodSpecies::Pine => "Universally available. Found at all lumber yards and big box stores. Very sustainable and fast-growing. Very affordable ($2-5/bf).",
            WoodSpecies::Walnut => "Common but more expensive. Available at most specialty lumber yards. Sustainable but slower growing. Premium pricing ($10-15/bf).",
            WoodSpecies::Cherry => "Readily available in North America. Most specialty lumber yards stock it. Sustainable domestic source. Premium pricing ($8-12/bf).",
            WoodSpecies::Ash => "Availability declining due to emerald ash borer. May be limited in affected regions. Act quickly while still available. Moderate pricing ($6-10/bf).",
            WoodSpecies::Birch => "Common in northern regions. Generally available at most lumber yards. Sustainable domestic source. Budget-friendly ($4-7/bf).",
            WoodSpecies::Mahogany => "Imported, limited availability. Genuine mahogany has sustainability concerns - look for certified sources. Premium lumber yards. Expensive ($15-25/bf).",
            WoodSpecies::Teak => "Limited availability, mostly imported. Premium lumber yards only. Sustainability concerns with old-growth - seek plantation teak. Very expensive ($25-40/bf).",
            WoodSpecies::Poplar => "Extremely common and inexpensive. Available at virtually all lumber yards. Very sustainable and fast-growing. Budget ($3-5/bf).",
            WoodSpecies::Cedar => "Widely available, especially Western Red Cedar. Most lumber yards carry it. Sustainable and renewable. Affordable ($4-7/bf).",
            WoodSpecies::Hickory => "Common in eastern North America. Specialty lumber yards usually stock it. Sustainable but slow-growing. Moderate pricing ($7-10/bf).",
            WoodSpecies::Alder => "Common on West Coast, less so elsewhere. May need to special order in other regions. Sustainable. Budget-friendly ($4-6/bf).",
            WoodSpecies::Beech => "Good availability in eastern North America and Europe. Most specialty lumber yards stock it. Sustainable. Moderate pricing ($5-8/bf).",
            WoodSpecies::Sapele => "Imported from Africa. Good availability as mahogany alternative. Better sustainability than mahogany. Premium lumber yards. Expensive ($10-15/bf).",
            WoodSpecies::Padauk => "Imported from Africa. Specialty lumber yards and online retailers. Moderate sustainability concerns. Expensive ($12-18/bf).",
            WoodSpecies::Wenge => "Limited availability, imported from Africa. Sustainability concerns. Specialty exotic lumber dealers only. Very expensive ($20-30/bf).",
            WoodSpecies::Zebrawood => "Rare and expensive. Limited availability from specialty exotic lumber dealers. Sustainability concerns. Very expensive ($18-25/bf).",
            WoodSpecies::Rosewood => "CITES restricted - requires documentation and permits. Very limited availability. Sustainability critical - seek certified sources. Luxury pricing ($30-50+/bf).",
        }
    }

    /// Returns safety warnings and important considerations
    pub fn warnings(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "Contains tannic acid which can corrode metal fasteners; use stainless steel or brass. Can cause respiratory irritation when sanding.",
            WoodSpecies::RedOak => "Very porous grain requires grain filler for smooth finish. Not suitable for outdoor use as it's not rot-resistant.",
            WoodSpecies::Maple => "Prone to blotching when stained; use wood conditioner first. Difficult to hand plane due to hardness.",
            WoodSpecies::Pine => "Soft wood dents easily. Knots can be hard and cause tearout. Resinous species may bleed pitch.",
            WoodSpecies::Walnut => "Expensive - plan cuts carefully to minimize waste. Dust can cause allergic reactions in some people.",
            WoodSpecies::Cherry => "Color changes significantly over time - keep this in mind for matching pieces. Can be brittle at sharp edges.",
            WoodSpecies::Ash => "Susceptible to emerald ash borer; availability may be limited in some regions. Open grain requires filling.",
            WoodSpecies::Birch => "Can blotch when stained; always use wood conditioner. Avoid for outdoor use as it rots easily.",
            WoodSpecies::Mahogany => "Genuine mahogany is expensive and may have sustainability concerns. Dust can cause respiratory issues.",
            WoodSpecies::Teak => "Very expensive. Oils can interfere with glue adhesion; clean surfaces thoroughly. Dust causes irritation.",
            WoodSpecies::Poplar => "Color varies dramatically from white sapwood to green/purple heartwood. Not suitable for clear finishes.",
            WoodSpecies::Cedar => "Very soft - not suitable for high-wear surfaces. Aromatic oils may cause allergic reactions.",
            WoodSpecies::Hickory => "Dulls tools quickly. Difficult to machine and hard to nail without pre-drilling. Very heavy.",
            WoodSpecies::Alder => "Relatively soft for a hardwood - dents easily. Not suitable for high-wear applications.",
            WoodSpecies::Beech => "Prone to significant movement with humidity changes. Not suitable for outdoor use.",
            WoodSpecies::Sapele => "Interlocked grain makes it challenging to plane. Dust causes respiratory and skin irritation.",
            WoodSpecies::Padauk => "Color fades from bright orange to brown with UV exposure. Dust is irritating. Color bleeds easily.",
            WoodSpecies::Wenge => "Splinters can cause serious irritation and infection. Dust is highly toxic. Wear protection!",
            WoodSpecies::Zebrawood => "Grain direction changes constantly, causing tearout. Very expensive - plan carefully.",
            WoodSpecies::Rosewood => "CITES restricted - check regulations. Very expensive. Dust causes severe allergic reactions.",
        }
    }

    /// Returns best use cases and applications
    pub fn best_uses(&self) -> &str {
        match self {
            WoodSpecies::WhiteOak => "Fine furniture, cabinets, flooring, outdoor projects (naturally rot-resistant), barrels, boat building.",
            WoodSpecies::RedOak => "Indoor furniture, cabinets, flooring, trim work, beginner projects requiring hardwood.",
            WoodSpecies::Maple => "Cutting boards, workbenches, butcher blocks, flooring, turned items, musical instruments.",
            WoodSpecies::Pine => "Practice projects, construction lumber, painted furniture, rustic projects, shelving.",
            WoodSpecies::Walnut => "Fine furniture, cutting boards, gunstocks, musical instruments, decorative boxes, accent pieces.",
            WoodSpecies::Cherry => "Fine furniture, cabinets, interior millwork, turned objects, musical instruments.",
            WoodSpecies::Ash => "Tool handles, baseball bats, furniture, flooring, bentwood projects, sports equipment.",
            WoodSpecies::Birch => "Cabinets, plywood, turned objects, interior furniture, toys, dowels.",
            WoodSpecies::Mahogany => "Fine furniture, boat building, musical instruments, carving, decorative veneer.",
            WoodSpecies::Teak => "Outdoor furniture, boat decks, exterior trim, bathroom applications, high-end projects.",
            WoodSpecies::Poplar => "Painted furniture, drawer boxes, interior trim, practice projects, secondary wood in furniture.",
            WoodSpecies::Cedar => "Outdoor projects, closet lining, chests, fencing, siding, shingles, outdoor furniture.",
            WoodSpecies::Hickory => "Tool handles, drumsticks, ladder rungs, rustic furniture, flooring, smoking meats (chips).",
            WoodSpecies::Alder => "Painted cabinets and furniture, electric guitar bodies, carving, turned items.",
            WoodSpecies::Beech => "Furniture, flooring, bentwood projects, tool handles, cutting boards, workbenches.",
            WoodSpecies::Sapele => "Fine furniture, boat building, musical instruments, decorative veneer, mahogany substitute.",
            WoodSpecies::Padauk => "Accent pieces, turned objects, handles, decorative inlay, cutting boards, exterior projects.",
            WoodSpecies::Wenge => "Accent pieces, inlay, turned objects, high-end furniture details, musical instruments.",
            WoodSpecies::Zebrawood => "Decorative veneer, accent pieces, turned objects, small decorative boxes, inlay work.",
            WoodSpecies::Rosewood => "Musical instruments (fretboards, backs), fine furniture, turned objects, decorative boxes, inlay.",
        }
    }
}

// Display implementations for nice formatting
impl std::fmt::Display for WoodSpecies {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl std::fmt::Display for Hardness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Hardness::Soft => write!(f, "Soft"),
            Hardness::Medium => write!(f, "Medium"),
            Hardness::Hard => write!(f, "Hard"),
            Hardness::VeryHard => write!(f, "Very Hard"),
        }
    }
}

impl std::fmt::Display for GrainPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GrainPattern::Straight => write!(f, "Straight"),
            GrainPattern::Interlocked => write!(f, "Interlocked"),
            GrainPattern::Wavy => write!(f, "Wavy"),
            GrainPattern::Irregular => write!(f, "Irregular"),
        }
    }
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Difficulty::Easy => write!(f, "Easy"),
            Difficulty::Medium => write!(f, "Medium"),
            Difficulty::Hard => write!(f, "Hard"),
        }
    }
}

impl WoodProperties {
    /// Returns a formatted description of the wood properties
    pub fn description(&self) -> String {
        format!(
            "Janka: {:.0} lbf | Density: {:.1} lb/ft³ | Grain: {} | Workability: {} | ${:.2}/bf",
            self.janka_hardness,
            self.density,
            self.grain_pattern,
            self.workability,
            self.cost_per_bf
        )
    }
}