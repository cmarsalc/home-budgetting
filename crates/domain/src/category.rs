//! Hierarchical categories stored in an arena
use std::iter::successors;
use thiserror::Error;

/// Errors while managing a CategoryTree
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CategoryError {
    /// Parent is unknown
    #[error("unknown parent category")]
    UnknownParent,
    /// Empty category name
    #[error("category name is empty")]
    EmptyName,
    /// Sibling category with the same name is a duplicate category
    #[error("a sibling category with this name already exists")]
    DuplicateName,
}

/// A Category Unique Identifier
#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct CategoryId(usize);

/// A Category in the CategoryTree arena
#[derive(Debug)]
struct Node {
    name: String,
    parent: Option<CategoryId>,
}

/// An arena of categories
#[derive(Debug, Default)]
pub struct CategoryTree {
    nodes: Vec<Node>,
}

impl CategoryId {
    /// Returns a unique id of a CategoryId
    const fn id(self) -> usize {
        self.0
    }
}

impl CategoryTree {
    /// Creates a new CategoryTree arena
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a root node to the arena
    pub fn add_root(&mut self, name: &str) -> Result<CategoryId, CategoryError> {
        self.add_node(name, None)
    }

    /// Adds a child node to the arena
    pub fn add_child(
        &mut self,
        parent: CategoryId,
        name: &str,
    ) -> Result<CategoryId, CategoryError> {
        if parent.id() >= self.nodes.len() {
            return Err(CategoryError::UnknownParent);
        }
        self.add_node(name, Some(parent))
    }

    /// Returns the name of a category
    pub fn name(&self, id: CategoryId) -> &str {
        self.nodes[id.id()].name.as_str()
    }

    /// Returns the parent of a category
    pub fn parent(&self, id: CategoryId) -> Option<CategoryId> {
        self.nodes[id.id()].parent
    }

    /// Adds a node to the arena
    fn add_node(
        &mut self,
        name: &str,
        pid: Option<CategoryId>,
    ) -> Result<CategoryId, CategoryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CategoryError::EmptyName);
        }
        if self.nodes.iter().any(|n| n.name == name && n.parent == pid) {
            return Err(CategoryError::DuplicateName);
        }
        let id = CategoryId(self.nodes.len());
        self.nodes.push(Node {
            name: name.to_string(),
            parent: pid,
        });
        Ok(id)
    }

    /// Returns an iterator of CategoryId for every node
    fn ids(&self) -> impl Iterator<Item = CategoryId> {
        (0..self.nodes.len()).map(CategoryId)
    }

    /// Returns an iterator over the children of parent
    pub fn children(&self, parent: CategoryId) -> impl Iterator<Item = CategoryId> {
        self.ids()
            .filter(move |&cid| self.parent(cid) == Some(parent))
    }

    /// Returns an iterator over ancestors
    pub fn ancestors(&self, child: CategoryId) -> impl Iterator<Item = CategoryId> {
        successors(self.parent(child), move |&p| self.parent(p))
    }

    /// Whether a child is descendant of an ancestor
    pub fn is_descendant_of(&self, child: CategoryId, ancestor: CategoryId) -> bool {
        self.ancestors(child).any(|p| p == ancestor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (CategoryTree, CategoryId, CategoryId, CategoryId) {
        let mut t = CategoryTree::new();
        let food = t.add_root("Food").unwrap();
        let groceries = t.add_child(food, "Groceries").unwrap();
        let eating_out = t.add_child(food, "Eating out").unwrap();
        (t, food, groceries, eating_out)
    }

    #[test]
    fn names_and_parents() {
        let mut t = CategoryTree::new();
        let food = t.add_root("Food").unwrap();
        let groceries = t.add_child(food, "Groceries").unwrap();
        assert_eq!(t.name(groceries), "Groceries");
        assert_eq!(t.parent(groceries), Some(food));
        assert_eq!(t.parent(food), None);
    }

    #[test]
    fn navigation() {
        let (mut t, food, groceries, eating_out) = sample();
        let supermarket = t.add_child(groceries, "Supermarket").unwrap();
        assert_eq!(
            t.children(food).collect::<Vec<_>>(),
            vec![groceries, eating_out]
        );
        assert_eq!(
            t.ancestors(supermarket).collect::<Vec<_>>(),
            vec![groceries, food]
        );
        assert!(t.is_descendant_of(supermarket, food));
        assert!(!t.is_descendant_of(food, supermarket));
    }

    #[test]
    fn errors() {
        let (mut t, food, _, _) = sample();
        assert_eq!(
            t.add_child(food, "Groceries"),
            Err(CategoryError::DuplicateName)
        );
        assert_eq!(t.add_root("  "), Err(CategoryError::EmptyName));
        assert!(t.add_root("Groceries").is_ok()); // same name, different parent

        let mut other = CategoryTree::new();
        let mut far = other.add_root("A").unwrap();
        for name in ["B", "C", "D", "E"] {
            far = other.add_child(far, name).unwrap();
        }
        assert_eq!(t.add_child(far, "X"), Err(CategoryError::UnknownParent));
    }
}
