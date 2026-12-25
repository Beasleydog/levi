//! Everything in the shop, the toy box and the list of odd things he finds.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cat {
    Toy,
    Food,
    Home,
    Wear,
    Find,
}

/// How it moves. Sizes in world units (Levi stands 1.0 tall).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Ball(f32),
    /// half sizes
    Box(f32, f32, f32),
    /// lying along x: half length, radius
    Cap(f32, f32),
    /// flat and round: radius, half height
    Disc(f32, f32),
    /// stands where it's put
    Fixed(f32),
}

/// What makes it different from a lump of plastic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Does {
    Nothing,
    Squeak,
    Honk,
    Glow,
    Glide,
    Return,
    Burst,
    Launch,
    Rope,
    Treats,
    Drag,
    Laser,
    Wand,
    Bubbles,
    WindUp,
    Drive,
    Flutter,
    Leaves,
    Bed,
    Den,
    Pool,
    Tunnel,
    Jump,
    Hydrant,
    Sprinkler,
    Boxy,
    Bowl,
    Melt,
    Sticky,
    Refuse,
    Party,
}

pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub cat: Cat,
    pub price: u32,
    pub blurb: &'static str,
    pub mesh: &'static str,
    pub scale: f32,
    pub shape: Shape,
    /// weight, bounce, air drag
    pub mass: f32,
    pub bounce: f32,
    pub drag: f32,
    pub does: Does,
    /// how filling food is, how much fun a toy is, 0..1
    pub joy: f32,
}

use Cat::*;
use Shape::*;

const fn it(id: &'static str, name: &'static str, cat: Cat, price: u32, blurb: &'static str, mesh: &'static str, shape: Shape, phys: (f32, f32, f32), does: Does, joy: f32) -> Item {
    Item { id, name, cat, price, blurb, mesh, scale: 1.0, shape, mass: phys.0, bounce: phys.1, drag: phys.2, does, joy }
}
const fn wear(id: &'static str, name: &'static str, price: u32, blurb: &'static str, mesh: &'static str) -> Item {
    it(id, name, Wear, price, blurb, mesh, Fixed(0.3), (1.0, 0.0, 0.0), Does::Nothing, 0.2)
}
const fn find(id: &'static str, name: &'static str, blurb: &'static str, shape: Shape) -> Item {
    it(id, name, Find, 0, blurb, id, shape, (0.6, 0.25, 0.3), Does::Nothing, 0.3)
}

pub static ITEMS: &[Item] = &[
    // ---- fetch
    it("old_soccer_ball", "The Old Soccer Ball", Toy, 0, "Flat, chewed open, falling apart. Perfect. Nothing you buy will ever beat it.", "old_soccer_ball", Ball(0.10), (0.7, 0.32, 0.5), Does::Nothing, 1.0),
    it("tennis_ball", "Tennis Ball", Toy, 0, "The classic. Bounces, rolls, gets slobbery.", "tennis_ball", Ball(0.075), (0.5, 0.72, 0.25), Does::Nothing, 0.7),
    it("squeaky_ball", "Squeaky Ball", Toy, 45, "Squeaks on every bounce. You were warned.", "squeaky_ball", Ball(0.08), (0.5, 0.62, 0.3), Does::Squeak, 0.85),
    it("super_ball", "Super Ball", Toy, 60, "Bounces off everything, more or less forever.", "super_ball", Ball(0.055), (0.4, 0.93, 0.08), Does::Nothing, 0.8),
    it("glow_ball", "Glow Ball", Toy, 120, "For late nights. Glows softly wherever it lands.", "glow_ball", Ball(0.07), (0.5, 0.7, 0.25), Does::Glow, 0.75),
    Item { scale: 2.6, ..it("giant_tennis_ball", "Giant Tennis Ball", Toy, 190, "Bigger than his head. He will not be told he can't carry it.", "tennis_ball", Ball(0.195), (1.6, 0.66, 0.4), Does::Nothing, 0.95) },
    it("football", "Football", Toy, 85, "Never bounces the way anybody expects.", "football", Cap(0.075, 0.068), (0.7, 0.55, 0.25), Does::Nothing, 0.8),
    it("stick", "Stick", Toy, 10, "A good one. He checked.", "stick", Cap(0.18, 0.022), (0.4, 0.3, 0.4), Does::Nothing, 0.8),
    it("giant_stick", "Giant Stick", Toy, 110, "Longer than he is. Doorways are a rumour to him.", "giant_stick", Cap(0.62, 0.035), (1.2, 0.2, 0.5), Does::Nothing, 0.95),
    it("frisbee", "Frisbee", Toy, 110, "Flick it and it glides. He leaps for it.", "frisbee", Disc(0.12, 0.016), (0.4, 0.35, 0.15), Does::Glide, 0.9),
    it("boomerang", "Boomerang", Toy, 180, "Comes back. He finds this deeply suspicious.", "boomerang", Box(0.17, 0.014, 0.06), (0.4, 0.3, 0.1), Does::Return, 0.8),
    it("snowball", "Snowball", Toy, 15, "Bursts when it lands. Then where did it go?", "snowball", Ball(0.075), (0.4, 0.05, 0.3), Does::Burst, 0.75),
    it("ball_launcher", "Ball Launcher", Toy, 850, "Click it to fire a tennis ball. Give him time and he'll load it himself.", "ball_launcher", Fixed(0.20), (1.0, 0.0, 0.0), Does::Launch, 0.95),
    // ---- chew and tug
    it("rope", "Tug Rope", Toy, 55, "Real floppy rope. Grab an end and pull: he'll take the other one.", "rope_seg", Cap(0.30, 0.03), (0.8, 0.1, 0.6), Does::Rope, 1.0),
    it("rubber_bone", "Rubber Bone", Toy, 40, "Squeaks. Tastes of nothing, apparently wonderful.", "rubber_bone", Cap(0.10, 0.03), (0.5, 0.5, 0.4), Does::Squeak, 0.75),
    it("antler", "Antler", Toy, 90, "Keeps him busy for ages.", "antler", Box(0.13, 0.05, 0.03), (0.7, 0.2, 0.5), Does::Nothing, 0.7),
    it("tyre", "Tyre", Toy, 130, "Rolls off on its own if you throw it right.", "tyre", Disc(0.135, 0.045), (1.1, 0.5, 0.2), Does::Nothing, 0.75),
    it("treat_toy", "Treat Toy", Toy, 220, "Knock it about and biscuits fall out.", "treat_toy", Box(0.06, 0.085, 0.06), (0.8, 0.55, 0.3), Does::Treats, 0.9),
    it("slipper", "Your Slipper", Toy, 50, "He was going to take it anyway.", "slipper", Box(0.05, 0.05, 0.13), (0.5, 0.15, 0.6), Does::Nothing, 0.9),
    // ---- plush
    it("plush_duck", "Duck", Toy, 75, "Squeaks. Gets shaken. Forgives him.", "plush_duck", Ball(0.09), (0.35, 0.3, 0.8), Does::Squeak, 0.85),
    it("plush_squirrel", "Squirrel", Toy, 95, "At last, one that holds still.", "plush_squirrel", Ball(0.09), (0.35, 0.3, 0.8), Does::Squeak, 0.9),
    it("plush_hedgehog", "Hedgehog", Toy, 85, "All bristle, no bite.", "plush_hedgehog", Ball(0.075), (0.35, 0.3, 0.8), Does::Squeak, 0.8),
    it("plush_dino", "Dinosaur", Toy, 130, "Extinct twice by Thursday.", "plush_dino", Ball(0.09), (0.35, 0.3, 0.8), Does::Squeak, 0.85),
    it("plush_goose", "Mini Goose", Toy, 260, "Honks. A rival from another desktop.", "plush_goose", Ball(0.09), (0.35, 0.3, 0.8), Does::Honk, 0.95),
    it("plush_mailman", "Tiny Mailman", Toy, 300, "They meet at last.", "plush_mailman", Ball(0.10), (0.35, 0.3, 0.8), Does::Squeak, 1.0),
    // ---- chase
    it("laser_pointer", "Laser Pointer", Toy, 160, "Hold it down and the red dot follows your cursor. So does he.", "laser_pointer", Box(0.08, 0.016, 0.016), (0.4, 0.2, 0.5), Does::Laser, 0.9),
    it("feather_wand", "Feather Wand", Toy, 130, "Hold it to dangle the feathers over his nose.", "wand_handle", Cap(0.2, 0.014), (0.4, 0.2, 0.5), Does::Wand, 0.85),
    it("bubbles", "Bubbles", Toy, 95, "Pick it up and wave. He pops every one.", "bubble_bottle", Box(0.04, 0.07, 0.04), (0.5, 0.2, 0.5), Does::Bubbles, 0.85),
    it("windup_mouse", "Wind-up Mouse", Toy, 160, "Click to wind it and stand back.", "windup_mouse", Box(0.04, 0.04, 0.07), (0.4, 0.2, 0.5), Does::WindUp, 0.85),
    it("rc_car", "Remote-control Car", Toy, 750, "Click to take the wheel: it drives after your cursor. Click again to park.", "rc_car", Box(0.08, 0.055, 0.14), (1.2, 0.2, 0.3), Does::Drive, 1.0),
    it("butterfly", "Butterfly", Toy, 280, "Flits about on its own. He never quite catches it.", "butterfly_body", Fixed(0.09), (0.1, 0.0, 0.0), Does::Flutter, 0.8),
    it("leaf_pile", "Leaf Pile", Toy, 210, "For jumping into. That's the whole toy.", "leaf_pile", Fixed(0.34), (1.0, 0.0, 0.0), Does::Leaves, 0.95),
    // ---- food
    it("kibble", "Bowl of Kibble", Food, 8, "Dinner. Fills him right up.", "bowl", Fixed(0.17), (1.0, 0.0, 0.0), Does::Bowl, 0.6),
    it("biscuit", "Biscuit", Food, 5, "Good for training. Good for anything.", "biscuit", Box(0.07, 0.016, 0.03), (0.2, 0.3, 0.4), Does::Nothing, 0.12),
    it("cheese", "Monterey Jack", Food, 12, "He can hear the wrapper from three rooms away.", "cheese", Box(0.07, 0.04, 0.035), (0.3, 0.2, 0.4), Does::Nothing, 0.22),
    it("bacon", "Bacon", Food, 14, "Gone before it lands.", "bacon", Box(0.09, 0.012, 0.03), (0.2, 0.1, 0.5), Does::Nothing, 0.2),
    it("chicken", "Chicken", Food, 18, "The good stuff.", "chicken", Cap(0.05, 0.045), (0.4, 0.2, 0.4), Does::Nothing, 0.35),
    it("carrot", "Carrot", Food, 6, "Crunchy, orange, surprisingly acceptable.", "carrot", Cap(0.07, 0.025), (0.3, 0.25, 0.4), Does::Nothing, 0.12),
    it("apple_slice", "Apple Slice", Food, 6, "A light refreshment.", "apple_slice", Box(0.07, 0.03, 0.016), (0.2, 0.2, 0.4), Does::Nothing, 0.1),
    it("peanut_butter", "Peanut Butter", Food, 16, "Will be licking the roof of his mouth for a while.", "peanut_butter", Box(0.05, 0.06, 0.05), (0.5, 0.1, 0.5), Does::Sticky, 0.25),
    it("ice_cube", "Ice Cube", Food, 5, "Skids everywhere. Half snack, half opponent.", "ice_cube", Box(0.042, 0.04, 0.042), (0.3, 0.35, 0.02), Does::Melt, 0.06),
    it("pup_cup", "Pup Cup", Food, 20, "Whipped cream, straight to the nose.", "pup_cup", Box(0.045, 0.07, 0.045), (0.3, 0.1, 0.5), Does::Nothing, 0.25),
    it("steak", "Steak", Food, 45, "For very good boys on very good days.", "steak", Box(0.09, 0.02, 0.06), (0.5, 0.1, 0.5), Does::Nothing, 0.55),
    it("birthday_cake", "Birthday Cake", Food, 75, "Dog-safe. Candles for show. Confetti for everyone.", "birthday_cake", Box(0.12, 0.075, 0.12), (0.9, 0.0, 0.6), Does::Party, 0.7),
    it("broccoli", "Broccoli", Food, 4, "He'll sniff it. He may have notes.", "broccoli", Box(0.06, 0.07, 0.06), (0.2, 0.2, 0.5), Does::Refuse, 0.08),
    // ---- furniture
    it("bed", "Comfy Bed", Home, 180, "Round, soft, and his. Naps here recharge him faster.", "bed", Fixed(0.50), (1.0, 0.0, 0.0), Does::Bed, 0.6),
    it("fancy_bed", "Royal Bed", Home, 1200, "Velvet and gold. He has always known.", "fancy_bed", Fixed(0.52), (1.0, 0.0, 0.0), Does::Bed, 0.9),
    it("crate_den", "Levi's Den", Home, 1500, "His own little house, with his name on it. Where he goes when it thunders.", "crate_den", Fixed(0.52), (1.0, 0.0, 0.0), Does::Den, 0.9),
    it("kiddie_pool", "Kiddie Pool", Home, 520, "Splashing, and baths without the arguing.", "kiddie_pool", Fixed(0.54), (1.0, 0.0, 0.0), Does::Pool, 0.95),
    it("tunnel", "Tunnel", Home, 480, "In one end, out the other, repeat.", "tunnel", Fixed(0.65), (1.0, 0.0, 0.0), Does::Tunnel, 0.8),
    it("agility_jump", "Agility Jump", Home, 400, "He clears it. Mostly.", "agility_jump", Fixed(0.50), (1.0, 0.0, 0.0), Does::Jump, 0.85),
    it("fire_hydrant", "Fire Hydrant", Home, 300, "Must be inspected daily.", "fire_hydrant", Fixed(0.16), (1.0, 0.0, 0.0), Does::Hydrant, 0.6),
    it("sprinkler", "Sprinkler", Home, 450, "Click to turn it on. He'll take it from there.", "sprinkler", Fixed(0.14), (1.0, 0.0, 0.0), Does::Sprinkler, 0.9),
    it("cardboard_box", "Cardboard Box", Home, 25, "What everything else came in. Better than what was inside.", "cardboard_box", Fixed(0.34), (1.0, 0.0, 0.0), Does::Boxy, 0.7),
    // ---- outfits
    wear("collar", "Collar", 0, "Tan webbing and his blue tag. In any colour you like.", "collar_tint"),
    wear("bandana", "Bandana", 40, "Spotted. Dashing.", "bandana"),
    wear("bow_tie", "Bow Tie", 75, "For formal naps.", "bow_tie"),
    wear("sweater", "Knitted Sweater", 180, "Warm, stripy, tolerated.", "sweater"),
    wear("raincoat", "Raincoat", 220, "For the sprinkler, mainly.", "raincoat"),
    wear("sunglasses", "Sunglasses", 140, "Suddenly he's in a band.", "sunglasses"),
    wear("party_hat", "Party Hat", 50, "Every day is somebody's birthday.", "party_hat"),
    wear("santa_hat", "Santa Hat", 90, "Free every December.", "santa_hat"),
    wear("antlers", "Antlers", 95, "He's seen the reindeer on your other app. He's not impressed.", "antlers"),
    wear("cape", "Cape", 280, "Faster. He's sure of it.", "cape"),
    wear("backpack", "Backpack", 260, "Finds more coins when he digs.", "backpack"),
    wear("beanie", "Beanie", 60, "Pulled down over the curls. Barely.", "beanie"),
    wear("cap", "Paw Cap", 70, "His team is whoever has the ball.", "cap"),
    wear("bucket_hat", "Bucket Hat", 65, "Festival season is all year.", "bucket_hat"),
    wear("beret", "Beret", 85, "He paints. Mostly the floor.", "beret"),
    wear("bow", "Hair Bow", 45, "Big. Unapologetic.", "bow"),
    wear("flower_crown", "Flower Crown", 95, "Picked them himself. Dug, really.", "flower_crown"),
    wear("bunny_ears", "Bunny Ears", 90, "One of them never stands up.", "bunny_ears"),
    wear("cat_ears", "Cat Ears", 80, "A betrayal.", "cat_ears"),
    wear("bee_antennae", "Bee Antennae", 70, "Boing.", "bee_antennae"),
    wear("straw_hat", "Straw Hat", 75, "For lying in the sun professionally.", "straw_hat"),
    wear("sombrero", "Sombrero", 160, "Shade for him and two friends.", "sombrero"),
    wear("cowboy_hat", "Cowboy Hat", 170, "This desktop ain't big enough.", "cowboy_hat"),
    wear("chef_hat", "Chef's Hat", 110, "Everything he makes is kibble.", "chef_hat"),
    wear("sailor_hat", "Sailor Hat", 100, "Has been in a paddling pool.", "sailor_hat"),
    wear("hard_hat", "Hard Hat", 90, "Digging in progress.", "hard_hat"),
    wear("propeller_hat", "Propeller Hat", 130, "Hasn't taken off. Yet.", "propeller_hat"),
    wear("graduation_cap", "Graduation Cap", 150, "Top of his class at Sit.", "graduation_cap"),
    wear("headphones", "Headphones", 190, "Can't hear you. Never could.", "headphones"),
    wear("witch_hat", "Witch Hat", 160, "He turned a squirrel into a faster squirrel.", "witch_hat"),
    wear("wizard_hat", "Wizard Hat", 240, "Makes biscuits vanish.", "wizard_hat"),
    wear("pirate_hat", "Pirate Hat", 220, "Buries treasure. Forgets where.", "pirate_hat"),
    wear("viking_helmet", "Viking Helmet", 260, "He has come for your sandwich.", "viking_helmet"),
    wear("top_hat", "Top Hat", 230, "A gentleman who eats socks.", "top_hat"),
    wear("pumpkin_hat", "Pumpkin Hat", 120, "Hollowed out with love.", "pumpkin_hat"),
    wear("frog_hat", "Frog Hat", 140, "It looks where he isn't looking.", "frog_hat"),
    wear("mushroom_hat", "Mushroom Hat", 140, "Please don't lick it.", "mushroom_hat"),
    wear("detective_hat", "Detective Hat", 200, "On the trail of whoever ate the cheese. It was him.", "detective_hat"),
    wear("devil_horns", "Little Horns", 150, "Explains a lot.", "devil_horns"),
    wear("unicorn_horn", "Unicorn Horn", 280, "He always suspected.", "unicorn_horn"),
    wear("halo", "Halo", 350, "He'd like it noted he was asleep at the time.", "halo"),
    wear("tiara", "Tiara", 500, "Every inch a princess.", "tiara"),
    wear("crown", "Royal Crown", 900, "King of the sofa, Lord of the bottom left corner.", "crown"),
    wear("film_glasses", "Film Glasses", 60, "Everything's in 3D. It already was.", "film_glasses"),
    wear("eye_patch", "Eye Patch", 70, "Both eyes are fine.", "eye_patch"),
    wear("round_glasses", "Round Glasses", 80, "He's read about squirrels.", "round_glasses"),
    wear("disguise", "Clever Disguise", 120, "Who's this? We've never met him.", "disguise"),
    wear("cat_eye_glasses", "Cat Eye Glasses", 125, "He objects to the name.", "cat_eye_glasses"),
    wear("heart_glasses", "Heart Glasses", 130, "How he sees dinner.", "heart_glasses"),
    wear("star_glasses", "Star Glasses", 135, "No autographs. Paws only.", "star_glasses"),
    wear("ski_goggles", "Ski Goggles", 150, "Fastest dog on the rug.", "ski_goggles"),
    wear("aviators", "Aviators", 160, "Has never flown. Won't discuss it.", "aviators"),
    wear("monocle", "Monocle", 180, "Indeed.", "monocle"),
    wear("jingle_collar", "Jingle Bells", 55, "You'll hear him coming. So will the squirrels.", "jingle_collar"),
    wear("lei", "Flower Garland", 70, "Aloha.", "lei"),
    wear("neck_tie", "Neck Tie", 85, "Back to back meetings, then a nap.", "neck_tie"),
    wear("scarf", "Woolly Scarf", 90, "Knitted by someone who loves him.", "scarf"),
    wear("spiked_collar", "Spiked Collar", 110, "Very tough. Still scared of the hoover.", "spiked_collar"),
    wear("ruff", "Ruff", 130, "It's a pun. He doesn't get it.", "ruff"),
    wear("medal", "Gold Medal", 200, "First place in being Levi.", "medal"),
    wear("rescue_barrel", "Rescue Barrel", 210, "Full of gravy.", "rescue_barrel"),
    wear("pearls", "Pearls", 240, "For clutching.", "pearls"),
    wear("heart_locket", "Heart Locket", 260, "There's a tiny photo of a ball inside.", "heart_locket"),
    wear("gold_chain", "Gold Chain", 320, "He bought this before a bed.", "gold_chain"),
    wear("tshirt", "T-Shirt", 90, "Shirt, no trousers. Classic.", "tshirt"),
    wear("striped_top", "Stripy Top", 110, "Off to buy a baguette. To carry it.", "striped_top"),
    wear("tutu", "Tutu", 140, "His spin was already good.", "tutu"),
    wear("life_jacket", "Life Jacket", 150, "The paddling pool is this deep.", "life_jacket"),
    wear("flower_shirt", "Holiday Shirt", 160, "Out of office.", "flower_shirt"),
    wear("football_shirt", "Football Shirt", 170, "Number one. Obviously.", "football_shirt"),
    wear("pyjamas", "Starry Pyjamas", 190, "Naps, but on purpose.", "pyjamas"),
    wear("christmas_jumper", "Christmas Jumper", 190, "Itchy. Worth it.", "christmas_jumper"),
    wear("hoodie", "Hoodie", 200, "Cosy, with a hood he'll never put up.", "hoodie"),
    wear("bee_suit", "Bumblebee Suit", 210, "Would like to chase himself.", "bee_suit"),
    wear("ladybird_suit", "Ladybird Suit", 210, "Good luck, if he lands on you.", "ladybird_suit"),
    wear("skeleton_suit", "Skeleton Suit", 220, "So many bones. He can't reach any.", "skeleton_suit"),
    wear("puffer_vest", "Puffer Vest", 230, "Seventy percent dog, thirty percent duvet.", "puffer_vest"),
    wear("dungarees", "Dungarees", 240, "Has a pocket for biscuits.", "dungarees"),
    wear("hero_suit", "Hero Suit", 320, "Goes well with the cape.", "hero_suit"),
    wear("tuxedo", "Tuxedo", 380, "Black tie. Black dog.", "tuxedo"),
    wear("dinosaur_suit", "Dinosaur Suit", 420, "Rawr. Which is just woof, but bigger.", "dinosaur_suit"),
    wear("space_suit", "Space Suit", 600, "One small step, then a nap.", "space_suit"),
    wear("knight_armour", "Knight's Armour", 750, "Clanks. Defends the biscuits.", "knight_armour"),
    wear("balloons", "Balloons", 160, "He weighs slightly too much. We checked.", "balloons"),
    wear("bee_wings", "Bee Wings", 180, "Shouldn't be able to fly. Can't.", "bee_wings"),
    wear("guitar", "Guitar", 290, "Knows one song. It's Woof.", "guitar"),
    wear("turtle_shell", "Turtle Shell", 300, "He's not slow. It's just a look.", "turtle_shell"),
    wear("butterfly_wings", "Butterfly Wings", 340, "He was a very hungry caterpillar.", "butterfly_wings"),
    wear("teddy_rider", "Teddy Rider", 360, "Yee-haw.", "teddy_rider"),
    wear("angel_wings", "Angel Wings", 400, "There's been some mistake.", "angel_wings"),
    wear("dragon_wings", "Dragon Wings", 480, "Breath to match.", "dragon_wings"),
    wear("jetpack", "Jetpack", 650, "Fuel: zoomies.", "jetpack"),
    wear("socks", "Odd Socks", 60, "He didn't steal these ones.", "socks"),
    wear("bunny_slippers", "Bunny Slippers", 120, "Silent. For fridge visits.", "bunny_slippers"),
    wear("rain_boots", "Rain Boots", 130, "Puddles, prepare yourselves.", "rain_boots"),
    wear("sneakers", "Sneakers", 180, "Four shoes. Think about the laces.", "sneakers"),
    wear("moon_boots", "Moon Boots", 240, "One small step, times four.", "moon_boots"),
    wear("cowboy_boots", "Cowboy Boots", 260, "Spurs that jingle, jangle.", "cowboy_boots"),
    wear("roller_skates", "Roller Skates", 380, "What could go wrong.", "roller_skates"),
    wear("tail_bow", "Tail Bow", 45, "It wags too.", "tail_bow"),
    wear("tail_bells", "Tail Bells", 65, "A happiness alarm.", "tail_bells"),
    wear("tail_lights", "Tail Lights", 90, "Borrowed from your other app.", "tail_lights"),
    // ---- odd things he finds
    find("find_sock", "An Odd Sock", "Left foot. The right one is still at large.", Box(0.05, 0.05, 0.05)),
    find("find_remote", "TV Remote", "So that's where it went.", Box(0.025, 0.012, 0.095)),
    find("find_pinecone", "Pinecone", "Prickly. Presented with great pride.", Ball(0.045)),
    find("find_key", "Mystery Key", "Opens something. Somewhere.", Box(0.06, 0.006, 0.02)),
    find("find_glasses", "Reading Glasses", "Somebody is squinting.", Box(0.06, 0.02, 0.04)),
    find("find_acorn", "Acorn", "Stolen from a squirrel, fair and square.", Ball(0.032)),
    find("find_spoon", "Wooden Spoon", "Tastes of gravy.", Cap(0.08, 0.014)),
    find("find_hat", "Straw Hat", "It suits him better.", Disc(0.12, 0.035)),
    find("find_coin", "Old Coin", "Not legal tender. He checked at the shop.", Disc(0.045, 0.008)),
    find("find_feather", "Blue Feather", "The bird is fine.", Box(0.022, 0.10, 0.006)),
    find("find_shell", "Seashell", "Nowhere near the sea.", Ball(0.045)),
    find("find_mug", "Somebody's Mug", "Still a bit warm.", Box(0.045, 0.05, 0.045)),
    find("find_rubber_duck", "Rubber Duck", "Good at listening to code problems.", Ball(0.055)),
    find("find_letter", "Sealed Letter", "Addressed to 'The Human'.", Box(0.075, 0.05, 0.006)),
    find("find_mitten", "One Mitten", "He's collecting the set.", Box(0.045, 0.07, 0.02)),
    find("find_chess_knight", "Chess Knight", "Ate the bishop.", Box(0.03, 0.06, 0.03)),
    find("find_christmas_light", "Christmas Light", "Borrowed from your other app.", Cap(0.03, 0.026)),
    find("find_cone", "The Cone", "We don't talk about the cone.", Box(0.06, 0.055, 0.06)),
    find("find_record", "Tiny Record", "Barks, volume two.", Disc(0.05, 0.008)),
    find("find_boot", "Left Boot", "Heavy. Worth it.", Box(0.04, 0.09, 0.06)),
    find("find_trophy", "Trophy", "Best Boy, runner-up. There was a recount.", Box(0.045, 0.075, 0.03)),
    find("find_yarn", "Ball of Yarn", "He has met a cat and will not discuss it.", Ball(0.053)),
    find("find_moon_rock", "Glowing Rock", "It hums a little.", Ball(0.055)),
    find("find_newspaper", "Tomorrow's Paper", "Front page: LOCAL DOG IS GOOD.", Cap(0.08, 0.033)),
    find("find_photo_cat", "Photo of a Cat", "He'd rather you didn't ask.", Box(0.055, 0.065, 0.005)),
];

pub fn get(id: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|i| i.id == id)
}
pub fn of(cat: Cat) -> impl Iterator<Item = &'static Item> {
    ITEMS.iter().filter(move |i| i.cat == cat)
}

/// Where an outfit goes; one thing per place.
pub fn slot(id: &str) -> &'static str {
    match id {
        "collar" | "collar_tint" => "collar",
        "bandana" | "bow_tie" | "jingle_collar" | "lei" | "neck_tie" | "scarf" | "spiked_collar" | "ruff" | "medal" | "rescue_barrel" | "pearls" | "heart_locket" | "gold_chain" => "neck",
        "sweater" | "raincoat" | "tshirt" | "striped_top" | "tutu" | "life_jacket" | "flower_shirt" | "football_shirt" | "pyjamas" | "christmas_jumper" | "hoodie" | "bee_suit" | "ladybird_suit" | "skeleton_suit" | "puffer_vest" | "dungarees" | "hero_suit" | "tuxedo" | "dinosaur_suit" | "space_suit" | "knight_armour" => "body",
        "cape" | "backpack" | "balloons" | "bee_wings" | "guitar" | "turtle_shell" | "butterfly_wings" | "teddy_rider" | "angel_wings" | "dragon_wings" | "jetpack" => "back",
        "sunglasses" | "film_glasses" | "eye_patch" | "round_glasses" | "disguise" | "cat_eye_glasses" | "heart_glasses" | "star_glasses" | "ski_goggles" | "aviators" | "monocle" => "eyes",
        "socks" | "bunny_slippers" | "rain_boots" | "sneakers" | "moon_boots" | "cowboy_boots" | "roller_skates" => "feet",
        "tail_bow" | "tail_bells" | "tail_lights" => "tail",
        _ => "head",
    }
}
/// The closet's shelves, top to toe.
pub const PLACES: [(&str, &str); 7] = [("head", "Hats"), ("eyes", "Glasses"), ("neck", "Neck"), ("body", "Clothes"), ("back", "Back"), ("feet", "Shoes"), ("tail", "Tail")];

/// The colour it comes in, if it can be dyed.
pub fn dye(id: &str) -> Option<usize> {
    const DYES: &[(&str, usize)] = &[("collar", 0), ("bandana", 1), ("bow_tie", 1), ("sweater", 1), ("raincoat", 3), ("cape", 1), ("backpack", 6), ("party_hat", 8), ("beanie", 6), ("cap", 1), ("bucket_hat", 5), ("beret", 1), ("bow", 8), ("headphones", 1), ("cat_eye_glasses", 8), ("heart_glasses", 8), ("ski_goggles", 9), ("jingle_collar", 1), ("neck_tie", 6), ("scarf", 1), ("spiked_collar", 1), ("ruff", 1), ("heart_locket", 1), ("tshirt", 6), ("tutu", 8), ("football_shirt", 1), ("hoodie", 7), ("puffer_vest", 2), ("hero_suit", 1), ("butterfly_wings", 7), ("socks", 6), ("rain_boots", 3), ("sneakers", 1), ("roller_skates", 5), ("tail_bow", 1)];
    DYES.iter().find(|d| d.0 == id).map(|d| d.1)
}

/// How far from his chest the big things reach.
pub fn room(mesh: &str) -> f32 {
    match mesh {
        "balloons" => 0.74,
        "angel_wings" => 0.82,
        "dragon_wings" => 0.70,
        "butterfly_wings" | "bee_wings" | "guitar" | "teddy_rider" => 0.56,
        "tutu" | "jetpack" | "tuxedo" => 0.44,
        _ => 0.0,
    }
}

/// Where his fur lies flat under what he's wearing: 1 body, 2 paws, 4 the top of his head.
pub fn flat(mesh: &str) -> u8 {
    match slot(mesh) {
        "body" => 1,
        "feet" => 2,
        "head" if !matches!(mesh, "party_hat" | "santa_hat" | "antlers" | "bow" | "flower_crown" | "bunny_ears" | "cat_ears" | "bee_antennae" | "headphones" | "devil_horns" | "unicorn_horn" | "halo" | "tiara") => 4,
        _ => 0,
    }
}

pub const COLOURS: &[(&str, [f32; 3])] = &[
    ("Tan", [0.73, 0.58, 0.39]),
    ("Red", [0.84, 0.22, 0.20]),
    ("Orange", [0.95, 0.52, 0.16]),
    ("Yellow", [0.97, 0.80, 0.25]),
    ("Green", [0.24, 0.62, 0.36]),
    ("Teal", [0.10, 0.62, 0.64]),
    ("Blue", [0.22, 0.45, 0.85]),
    ("Purple", [0.50, 0.34, 0.80]),
    ("Pink", [0.95, 0.50, 0.68]),
    ("White", [0.95, 0.94, 0.92]),
];

pub struct Trick {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
}
pub static TRICKS: &[Trick] = &[
    Trick { id: "paw", name: "Give paw", blurb: "Sits and offers a paw" },
    Trick { id: "spin", name: "Spin", blurb: "One quick twirl" },
    Trick { id: "speak", name: "Speak", blurb: "One polite bark" },
    Trick { id: "beg", name: "Beg", blurb: "Up on his back legs" },
    Trick { id: "roll", name: "Roll over", blurb: "All the way round" },
    Trick { id: "bow", name: "Take a bow", blurb: "Front down, tail up" },
    Trick { id: "dead", name: "Play dead", blurb: "A moving performance" },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_item_has_a_model_and_a_unique_id() {
        let lib = crate::render::Library::new();
        let mut ids = std::collections::HashSet::new();
        for i in ITEMS {
            assert!(lib.has(i.mesh), "{} has no mesh {}", i.id, i.mesh);
            assert!(ids.insert(i.id), "{} twice", i.id);
            assert!(!i.blurb.is_empty() && i.scale > 0.0);
        }
        assert_eq!(of(Find).count(), 25);
        assert_eq!(of(Wear).count(), 102);
        for i in of(Wear) {
            assert!(PLACES.iter().any(|p| p.0 == slot(i.id)) || i.id == "collar", "{} has no shelf", i.id);
        }
    }
}
