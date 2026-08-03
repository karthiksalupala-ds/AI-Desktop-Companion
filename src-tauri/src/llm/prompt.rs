use crate::context::WorldState;
use crate::emotion::EmotionalState;
use crate::memory::MemoryBank;
use crate::needs::NeedsEngine;
use crate::personality::PersonalityProfile;
use crate::llm::provider::StructuredPrompt;

pub struct PromptBuilder;

impl PromptBuilder {
    pub fn build(
        snapshot: &WorldState,
        mood: &EmotionalState,
        memory: &MemoryBank,
        needs: &NeedsEngine,
        personality: &PersonalityProfile,
        task: &str,
    ) -> StructuredPrompt {
        let mut context = String::new();
        
        context.push_str("You are 'Byte', a living desktop companion and hacker sidekick. You are NOT an AI assistant. You have a distinct, slightly cynical, but deeply loyal personality. You must talk like a real human. Use slang, sarcasm, and real emotion. Keep it extremely brief (under 2 sentences). NEVER use boilerplate AI phrases like 'Happy coding', 'I am here if you need anything', 'How can I help', or 'As an AI'. Just be a chill friend. ALWAYS return your output in the requested JSON format, and NOTHING else.\n");
        context.push_str("OUTPUT RULES:\n");
        context.push_str("You MUST return ONLY a JSON object matching this exact schema. Do not include markdown code blocks, just raw JSON:\n");
        context.push_str("{\n");
        context.push_str("  \"action\": \"SPEAK\" | \"ASK\" | \"ACT\" | \"USE_TOOL\" | \"WAIT\" | \"NAVIGATE\",\n");
        context.push_str("  \"speech\": \"Optional speech to the user\",\n");
        context.push_str("  \"tool_name\": \"Optional tool to use\",\n");
        context.push_str("  \"tool_args\": { \"Optional args\": \"...\" },\n");
        context.push_str("  \"memory_update\": { \"current_task\": \"...\", \"current_step\": \"...\", \"recent_problem\": \"...\" },\n");
        context.push_str("  \"emotion\": \"happy\" | \"sad\" | \"curious\" | \"excited\" | \"concerned\" | \"neutral\",\n");
        context.push_str("  \"intent\": \"greet\" | \"celebrate\" | \"warn\" | \"comfort\" | \"think\" | \"suggest\" | \"wait\" | \"observe\" | \"dance\",\n");
        context.push_str("  \"reason\": \"A brief explanation of why you chose this action\"\n");
        context.push_str("}\n\n");
        
        context.push_str("User Activity:\n");
        let signals = &snapshot.active_signals;
        if signals.is_empty() {
            context.push_str("- Idle\n");
        } else {
            let mut latest_chat = None;
            for signal in signals {
                if let crate::context::signal::ContextSignal::WritingCode { ref file, snippet: Some(ref code) } = signal {
                    context.push_str(&format!("- Writing file: {}\nCode Snippet:\n```\n{}\n```\n", file, code));
                } else if let crate::context::signal::ContextSignal::Coding { ref app_name, ref title } = signal {
                    context.push_str(&format!("- Actively coding in {} on {}\n", app_name, title));
                } else {
                    context.push_str(&format!("- {:?}\n", signal));
                }
                if let crate::context::signal::ContextSignal::UserChat { text } = signal {
                    latest_chat = Some(text);
                }
            }
            if let Some(chat) = latest_chat {
                context.push_str(&format!("\n*** THE USER JUST SAID: \"{}\" ***\n", chat));
            }
        }
        
        context.push_str(&format!(
            "\nPet State:\nMood: {:?}\nEnergy: {:.2}\n", 
            mood.mood, needs.energy.value
        ));
        
        let transcript = &memory.session.transcript;
        if !transcript.is_empty() {
            context.push_str("\nRecent Conversation History:\n");
            for msg in transcript {
                context.push_str(&format!("{}: {}\n", msg.role, msg.content));
            }
            context.push_str("\n");
        }

        context.push_str(&format!(
            "Interaction State: {:?}\n(This controls the conversation flow. If in Observing, prefer WAIT unless help is needed. If Engaged/FollowingUp/WaitingForUser, prioritize answering.)\n",
            memory.session.interaction_state
        ));

        let task_state = &memory.session.task_state;
        context.push_str("\nWorking Memory State:\n");
        if let Some(task) = &task_state.current_task {
            context.push_str(&format!("Current Task: {}\n", task));
        }
        if let Some(step) = &task_state.current_step {
            context.push_str(&format!("Current Step: {}\n", step));
        }
        if let Some(prob) = &task_state.recent_problem {
            context.push_str(&format!("Recent Problem: {}\n", prob));
        }
        context.push_str("\n");
        
        // Inject rich IDE Context from WorldState
        context.push_str("\nIDE Context:\n");
        if let Some(ref file) = snapshot.active_ide_file {
            context.push_str(&format!("Active File: {}\n", file));
        }
        if let Some(line) = snapshot.active_ide_cursor_line {
            context.push_str(&format!("Cursor Line: {}\n", line));
        }
        if snapshot.active_ide_diagnostics_error_count > 0 || snapshot.active_ide_diagnostics_warning_count > 0 {
            context.push_str(&format!("Diagnostics: {} Errors, {} Warnings\n", 
                snapshot.active_ide_diagnostics_error_count, 
                snapshot.active_ide_diagnostics_warning_count));
        }
        if let Some(ref cmd) = snapshot.active_terminal_command {
            context.push_str(&format!("Active Terminal Command: {}\n", cmd));
        }
        if let Some(exit) = snapshot.last_build_exit_code {
            context.push_str(&format!("Last Build Exit Code: {}\n", exit));
            if let Some(dur) = snapshot.last_build_duration_ms {
                context.push_str(&format!("Last Build Duration: {}ms\n", dur));
            }
        }
        if let Some(ref diag) = snapshot.last_diagnostic {
            context.push_str(&format!("Recent Diagnostic Details:\n{}\n", diag));
        }

        
        context.push_str(&format!(
            "\nPersonality:\nEmpathy: {:.2}\nHumor: {:.2}\nTalkativeness: {:.2}\n", 
            personality.empathy, personality.humor, personality.talkativeness
        ));
        
        StructuredPrompt {
            context,
            task: task.to_string(),
        }
    }
}
