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

        println!("[Registry] Scanned {} animations from {}", all_files.len(), dir);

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

        if self.recently_played.len() >= 6 {
            self.recently_played.pop_front();
        }
        self.recently_played.push_back(chosen.clone());

        chosen
    }
}
