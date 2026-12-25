//! Category class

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
    pub const fn id(self) -> usize {
        self.0
    }
}

impl CategoryTree {
    /// Creates a new CategoryTree arena
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a root node to the arena
    pub fn add_root(&mut self, name: &str) -> CategoryId {
        self.add_node(name, None)
    }

    /// Adds a child node to the arena
    pub fn add_child(&mut self, id: CategoryId, name: &str) -> CategoryId {
        assert!(id.id() < self.nodes.len(), "invalid CategoryId: {}", id.id());
        self.add_node(name, Some(id))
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
    fn add_node(&mut self, name: &str, pid: Option<CategoryId>) -> CategoryId {
        let id = CategoryId(self.nodes.len());
        self.nodes.push(Node {
            name: name.to_string(),
            parent: pid,
        });
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_parents() {
        let mut t = CategoryTree::new();
        let food = t.add_root("Food");
        let groceries = t.add_child(food, "Groceries");
        assert_eq!(t.name(groceries), "Groceries");
        assert_eq!(t.parent(groceries), Some(food));
        assert_eq!(t.parent(food), None);
    }
}
