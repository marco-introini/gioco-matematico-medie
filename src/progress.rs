use std::io;
use std::path::Path;

use crate::math::{Difficulty, EXERCISES, EXERCISE_COUNT};

const SAVE_FILE: &str = "progresso.txt";
const SAVE_HEADER: &str = "laboratorio-equazioni-v1";

#[derive(Clone, Debug)]
pub struct Progress {
    completed: Vec<bool>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            completed: vec![false; EXERCISE_COUNT],
        }
    }
}

impl Progress {
    pub fn load() -> Self {
        std::fs::read_to_string(SAVE_FILE)
            .ok()
            .and_then(|contents| Self::decode(&contents))
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        std::fs::write(Path::new(SAVE_FILE), self.encode())
    }

    pub fn mark_completed(&mut self, exercise_index: usize) {
        if let Some(completed) = self.completed.get_mut(exercise_index) {
            *completed = true;
        }
    }

    pub fn is_completed(&self, exercise_index: usize) -> bool {
        self.completed.get(exercise_index).copied().unwrap_or(false)
    }

    pub fn reset(&mut self) {
        self.completed.fill(false);
    }

    pub fn completed_count(&self) -> usize {
        self.completed
            .iter()
            .filter(|completed| **completed)
            .count()
    }

    pub fn completed_for(&self, difficulty: Difficulty) -> usize {
        difficulty
            .exercise_indices()
            .iter()
            .filter(|index| self.is_completed(**index))
            .count()
    }

    fn encode(&self) -> String {
        let markers: String = self
            .completed
            .iter()
            .map(|completed| if *completed { '1' } else { '0' })
            .collect();
        format!("{SAVE_HEADER}\n{markers}\n")
    }

    fn decode(contents: &str) -> Option<Self> {
        let mut lines = contents.lines();
        if lines.next()? != SAVE_HEADER {
            return None;
        }

        let markers = lines.next()?;
        if lines.next().is_some() || markers.len() != EXERCISE_COUNT {
            return None;
        }

        let mut progress = Self::default();
        for (index, marker) in markers.chars().enumerate() {
            match marker {
                '0' => {}
                '1' => progress.mark_completed(index),
                _ => return None,
            }
        }

        // Un file valido non deve contenere piu' esercizi di quelli noti.
        debug_assert_eq!(progress.completed.len(), EXERCISES.len());
        Some(progress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_round_trip_preserves_completed_exercises() {
        let mut progress = Progress::default();
        progress.mark_completed(0);
        progress.mark_completed(7);
        progress.mark_completed(17);

        let restored = Progress::decode(&progress.encode()).unwrap();
        assert!(restored.is_completed(0));
        assert!(restored.is_completed(7));
        assert!(restored.is_completed(17));
        assert_eq!(restored.completed_count(), 3);
    }

    #[test]
    fn invalid_save_data_is_rejected() {
        assert!(Progress::decode("formato-sbagliato\n000\n").is_none());
        assert!(Progress::decode("laboratorio-equazioni-v1\n000\n").is_none());
        let invalid_markers = "x".repeat(EXERCISE_COUNT);
        assert!(
            Progress::decode(&format!("laboratorio-equazioni-v1\n{invalid_markers}\n")).is_none()
        );
    }

    #[test]
    fn counts_are_scoped_by_difficulty() {
        let mut progress = Progress::default();
        progress.mark_completed(0);
        progress.mark_completed(6);
        progress.mark_completed(7);

        assert_eq!(progress.completed_for(Difficulty::Ripasso), 1);
        assert_eq!(progress.completed_for(Difficulty::Allenamento), 2);
        assert_eq!(progress.completed_for(Difficulty::Sfida), 0);
    }
}
