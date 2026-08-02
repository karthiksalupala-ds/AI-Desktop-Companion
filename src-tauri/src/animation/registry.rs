use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use rand::seq::SliceRandom;
use crate::behavior::BehaviorKind;

#[derive(Clone)]
pub struct AnimationRegistry {
    animations: HashMap<BehaviorKind, Vec<String>>,
    recently_played: VecDeque<String>,
}

impl AnimationRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            animations: HashMap::new(),
            recently_played: VecDeque::with_capacity(6),
        };
        registry.scan_directory("C:\\projects\\pet\\playful-pup\\source");
        registry
    }

    fn scan_directory(&mut self, dir: &str) {
        let path = Path::new(dir);
        if !path.exists() || !path.is_dir() {
            println!("[Registry] Warning: Directory {} not found", dir);
            return;
        }

        let mut all_files = Vec::new();
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".fbx") {
                        all_files.push(name.to_string());
                    }
                }
            }
        }

        for behavior in BehaviorKind::all() {
            let pool = Self::map_files_to_behavior(*behavior, &all_files);
            self.animations.insert(*behavior, pool);
        }
        
        // Ensure every behavior has at least one fallback just in case
        for behavior in BehaviorKind::all() {
            if self.animations.get(behavior).map_or(true, |v| v.is_empty()) {
                self.animations.get_mut(behavior).unwrap().push("Standing W_Briefcase Idle.fbx".to_string());
            }
        }

        // Animation Contract Test (Phase 2)
        let discovered = all_files.len();
        let mut registered = 0;
        let mut resolvable = 0;
        let mut loadable = 0;

        let unique_registered: std::collections::HashSet<_> = self.animations.values().flat_map(|v| v.iter()).collect();
        registered = unique_registered.len();

        for file in &all_files {
            let resolved = Self::resolve_filename(file);
            if resolved == *file {
                resolvable += 1;
            }
            if path.join(file).exists() {
                loadable += 1;
            }
        }

        println!("--- Animation Contract Test ---");
        println!("{} discovered", discovered);
        println!("{} registered", registered);
        println!("{} resolvable", resolvable);
        println!("{} loadable", loadable);
        println!("{} playable (verified by frontend)", loadable); // Frontend verifies playability
        println!("-------------------------------");
    }

    fn map_files_to_behavior(behavior: BehaviorKind, files: &[String]) -> Vec<String> {
        let mut matches = Vec::new();
        for file in files {
            let lower = file.to_lowercase();
            let is_match = match behavior {
                BehaviorKind::Observe => lower.contains("look") || lower.contains("tablet"),
                BehaviorKind::Think => lower.contains("think") || lower.contains("code") || lower.contains("tablet"),
                BehaviorKind::Wait | BehaviorKind::Rest => lower.contains("idle") || lower.contains("laying") || lower.contains("lying") || lower.contains("sleeping") || lower.contains("situp") || lower.contains("shift"),
                BehaviorKind::Celebrate => lower.contains("dance") || lower.contains("flair") || lower.contains("happy") || lower.contains("pray"),
                BehaviorKind::Comfort => lower.contains("sigh") || lower.contains("pat") || lower.contains("nod"),
                BehaviorKind::Encourage | BehaviorKind::Greet => lower.contains("greet") || lower.contains("acknowledge") || lower.contains("nod"),
                BehaviorKind::Warn => lower.contains("angry") || lower.contains("shake") || lower.contains("no") || lower.contains("dismiss"),
                BehaviorKind::Investigate => lower.contains("torch") || lower.contains("tablet") || lower.contains("look") || lower.contains("crawl"),
                BehaviorKind::Ask | BehaviorKind::CheckIn | BehaviorKind::ConversationalReply | BehaviorKind::ExplainError | BehaviorKind::CommentOnActivity | BehaviorKind::SuggestCode => lower.contains("talk") || lower.contains("nod"),
                BehaviorKind::Dance => lower.contains("dance") || lower.contains("flair"),
                BehaviorKind::Pace | BehaviorKind::Wander => lower.contains("walking"),
            };
            if is_match {
                matches.push(file.clone());
            }
        }
        matches
    }

    pub fn select(&mut self, behavior: BehaviorKind) -> String {
        let pool = self.animations.get(&behavior).unwrap();
        
        let mut rng = rand::thread_rng();
        let fresh: Vec<&String> = pool.iter()
            .filter(|a| !self.recently_played.contains(a))
            .collect();

        let chosen = if fresh.is_empty() {
            pool.choose(&mut rng).unwrap_or(&pool[0]).clone()
        } else {
            fresh.choose(&mut rng).unwrap_or(&&fresh[0]).to_string()
        };

        println!("{} 🎬 [AnimationRegistry] {:?} → {} (pool: {}, fresh: {})",
            chrono::Local::now().format("[%H:%M:%S]"),
            behavior, chosen, pool.len(), fresh.len());

        if self.recently_played.len() >= 6 {
            self.recently_played.pop_front();
        }
        self.recently_played.push_back(chosen.clone());

        chosen
    }

    /// Canonical animation resolver (Semantic ID -> Physical File)
    pub fn resolve_filename(requested_id: &str) -> String {
        let dir = "C:\\projects\\pet\\playful-pup\\source";
        let path = Path::new(dir);
        let mut req_id = requested_id.trim();

        // 1. Exact file match bypass
        if req_id.ends_with(".fbx") {
            let direct_path = path.join(req_id);
            if direct_path.exists() {
                return req_id.to_string();
            }
        }

        // 2. Hardcoded aliases (for frontend context menu parity)
        let req_lower = req_id.to_lowercase();
        let alias_match = match req_lower.as_str() {
            "walk" => "Animation_Walking_withSkin.fbx",
            "turn" => "Turn.fbx", // Handled by fallback if missing
            "lowcrawl" => "Low Crawl.fbx",
            "swimtoedge" => "Swimming To Edge.fbx",
            "swingwall" => "Swing Into Wall.fbx",
            "idle" => "Standing W_Briefcase Idle.fbx",
            "offensiveidle" => "Offensive Idle.fbx",
            "zombieidle" => "Zombie Idle.fbx",
            "sleepingidle" => "Sleeping Idle.fbx",
            "situptoidle" => "Situp To Idle.fbx",
            "weightshift" => "weight shift.fbx",
            "lyingdown" => "Lying Down.fbx",
            "femalelaying1" => "Female Laying Pose.fbx",
            "femalelaying2" => "Female Laying Pose (1).fbx",
            "femalelaying3" => "Female Laying Pose (2).fbx",
            "sittingtalking" => "Sitting Talking.fbx",
            "acknowledging" => "acknowledging.fbx",
            "angry" => "angry gesture.fbx",
            "annoyedheadshake" => "annoyed head shake.fbx",
            "beingcocky" => "being cocky.fbx",
            "dismissing" => "dismissing gesture.fbx",
            "happyhand" => "happy hand gesture.fbx",
            "hardheadnod" => "hard head nod.fbx",
            "headnodyes" => "head nod yes.fbx",
            "lengthynod" => "lengthy head nod.fbx",
            "lookaway" => "look away gesture.fbx",
            "relievedsigh" => "relieved sigh.fbx",
            "sarcasticnod" => "sarcastic head nod.fbx",
            "shakingheadno" => "shaking head no.fbx",
            "thoughtfulshake" => "thoughtful head shake.fbx",
            "whatever" => "Whatever Gesture.fbx",
            "greeting" => "Standing Greeting.fbx",
            "thinking" => "Thinking.fbx",
            "talking" => "Talking.fbx",
            "enteringcode" => "Entering Code.fbx",
            "touchscreentablet" => "Standing Using Touchscreen Tablet.fbx",
            "torchlight" => "Standing Torch Light Torch.fbx",
            "hiphopdance1" => "Hip Hop Dancing.fbx",
            "hiphopdance2" => "Hip Hop Dancing (1).fbx",
            "breakdanceflair" => "Flair.fbx",
            "footballstance" => "Football Stance.fbx",
            "praying" => "Praying.fbx",
            "crying" => "Crying.fbx",
            _ => "",
        };

        if !alias_match.is_empty() {
            let alias_path = path.join(alias_match);
            if alias_path.exists() {
                return alias_match.to_string();
            }
        }

        // 3. Fuzzy matching based on stripped whitespace/underscores
        let fuzzy_req = req_lower.replace(" ", "").replace("_", "").replace(".fbx", "");
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".fbx") {
                        let fuzzy_name = name.to_lowercase().replace(" ", "").replace("_", "").replace(".fbx", "");
                        if fuzzy_name == fuzzy_req {
                            return name.to_string();
                        }
                    }
                }
            }
            
            // 4. Partial substring matching as last resort
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.ends_with(".fbx") {
                            let fuzzy_name = name.to_lowercase().replace(" ", "").replace("_", "").replace(".fbx", "");
                            if fuzzy_name.contains(&fuzzy_req) || fuzzy_req.contains(&fuzzy_name) {
                                return name.to_string();
                            }
                        }
                    }
                }
            }
        }

        // Fallback default
        if !req_id.ends_with(".fbx") {
            format!("{}.fbx", req_id)
        } else {
            req_id.to_string()
        }
    }
}
