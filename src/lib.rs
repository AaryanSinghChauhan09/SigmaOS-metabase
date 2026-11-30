#![forbid(unsafe_code)]
//! SigmaOS Metabase integration: question and collection management.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MetabaseError {
    #[error("question not found: {0}")]
    QuestionNotFound(u32),
    #[error("collection not found: {0}")]
    CollectionNotFound(String),
    #[error("invalid query: {0}")]
    InvalidQuery(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetabaseQuestion {
    pub id: u32,
    pub name: String,
    pub query: String,
    pub collection: String,
    pub is_archived: bool,
}

impl MetabaseQuestion {
    pub fn new(id: u32, name: &str, query: &str, collection: &str) -> Result<Self, MetabaseError> {
        if query.trim().is_empty() {
            return Err(MetabaseError::InvalidQuery("query cannot be empty".into()));
        }
        Ok(Self {
            id,
            name: name.to_string(),
            query: query.to_string(),
            collection: collection.to_string(),
            is_archived: false,
        })
    }
    pub fn archive(&mut self) {
        self.is_archived = true;
    }
    pub fn restore(&mut self) {
        self.is_archived = false;
    }
}

pub struct MetabaseManager {
    questions: Vec<MetabaseQuestion>,
    collections: Vec<String>,
}

impl MetabaseManager {
    pub fn new() -> Self {
        Self {
            questions: Vec::new(),
            collections: Vec::new(),
        }
    }
    pub fn add_collection(&mut self, name: &str) {
        self.collections.push(name.to_string());
    }
    pub fn add_question(&mut self, q: MetabaseQuestion) -> Result<(), MetabaseError> {
        if !self.collections.contains(&q.collection) {
            return Err(MetabaseError::CollectionNotFound(q.collection.clone()));
        }
        self.questions.push(q);
        Ok(())
    }
    pub fn get_question(&self, id: u32) -> Result<&MetabaseQuestion, MetabaseError> {
        self.questions
            .iter()
            .find(|q| q.id == id)
            .ok_or(MetabaseError::QuestionNotFound(id))
    }
    pub fn active_questions(&self) -> Vec<&MetabaseQuestion> {
        self.questions.iter().filter(|q| !q.is_archived).collect()
    }
}

impl Default for MetabaseManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_question_to_collection_aaa() {
        // Arrange
        let mut mgr = MetabaseManager::new();
        mgr.add_collection("Marketing");
        let q = MetabaseQuestion::new(
            1,
            "Monthly Active Users",
            "SELECT COUNT(*) FROM users WHERE last_login > NOW() - INTERVAL '30 days'",
            "Marketing",
        )
        .unwrap();
        // Act
        mgr.add_question(q).unwrap();
        // Assert
        assert_eq!(mgr.active_questions().len(), 1);
    }
    #[test]
    fn test_archive_question_aaa() {
        // Arrange
        let mut mgr = MetabaseManager::new();
        mgr.add_collection("Reports");
        let q = MetabaseQuestion::new(2, "Old Report", "SELECT 1", "Reports").unwrap();
        mgr.add_question(q).unwrap();
        // Act
        mgr.questions[0].archive();
        // Assert
        assert!(mgr.active_questions().is_empty());
    }
    #[test]
    fn test_question_not_found_aaa() {
        // Arrange
        let mgr = MetabaseManager::new();
        // Act
        let result = mgr.get_question(999);
        // Assert
        assert!(matches!(result, Err(MetabaseError::QuestionNotFound(999))));
    }
    #[test]
    fn test_collection_not_found_aaa() {
        // Arrange
        let mut mgr = MetabaseManager::new();
        let q = MetabaseQuestion::new(1, "Orphan", "SELECT 1", "NonExistentCollection").unwrap();
        // Act
        let result = mgr.add_question(q);
        // Assert
        assert!(matches!(result, Err(MetabaseError::CollectionNotFound(_))));
    }

    #[test]
    fn test_question_restore_after_archive_aaa() {
        // Arrange
        let mut mgr = MetabaseManager::new();
        mgr.add_collection("C");
        let mut q = MetabaseQuestion::new(1, "Q", "SELECT 1", "C").unwrap();
        q.archive();
        mgr.add_question(q).unwrap();
        // Act
        mgr.questions[0].restore();
        // Assert
        assert_eq!(mgr.active_questions().len(), 1);
    }

    #[test]
    fn test_empty_query_rejected_aaa() {
        // Arrange / Act / Assert
        assert!(matches!(
            MetabaseQuestion::new(1, "Q", "   ", "C"),
            Err(MetabaseError::InvalidQuery(_))
        ));
    }

    #[test]
    fn test_question_fields_preserved_aaa() {
        // Arrange / Act
        let q = MetabaseQuestion::new(9, "Name", "SELECT 1", "Col").unwrap();
        // Assert
        assert_eq!(q.id, 9);
        assert_eq!(q.collection, "Col");
        assert!(!q.is_archived);
    }

    #[test]
    fn test_questions_across_collections_aaa() {
        // Arrange
        let mut mgr = MetabaseManager::new();
        mgr.add_collection("A");
        mgr.add_collection("B");
        // Act
        mgr.add_question(MetabaseQuestion::new(1, "Q1", "SELECT 1", "A").unwrap())
            .unwrap();
        mgr.add_question(MetabaseQuestion::new(2, "Q2", "SELECT 2", "B").unwrap())
            .unwrap();
        // Assert
        assert_eq!(mgr.active_questions().len(), 2);
    }

    #[test]
    fn test_get_question_by_id_aaa() {
        // Arrange
        let mut mgr = MetabaseManager::new();
        mgr.add_collection("C");
        mgr.add_question(MetabaseQuestion::new(42, "Answer", "SELECT 42", "C").unwrap())
            .unwrap();
        // Act / Assert
        assert_eq!(mgr.get_question(42).unwrap().name, "Answer");
    }
}
