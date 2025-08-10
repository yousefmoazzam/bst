use std::{cell::RefCell, ops::Deref};

#[derive(Debug)]
struct Node {
    value: u8,
    left: Option<Box<RefCell<Node>>>,
    right: Option<Box<RefCell<Node>>>,
}

struct Bst {
    root: Option<Box<RefCell<Node>>>,
}

impl Bst {
    fn new() -> Bst {
        Bst { root: None }
    }

    fn insert(&mut self, value: u8) {
        if self.root.is_none() {
            self.root = Some(Box::new(RefCell::new(Node {
                value,
                left: None,
                right: None,
            })));
            return;
        }

        self.insert_recurse(self.root.as_ref().unwrap(), value);
    }

    fn insert_recurse(&self, node: &Box<RefCell<Node>>, value: u8) {
        let is_value_less_than_current = value < node.deref().borrow().deref().value;

        if is_value_less_than_current {
            if let Some(ref left) = node.deref().borrow().deref().left {
                return self.insert_recurse(left, value);
            } else {
                node.deref().borrow_mut().left = Some(Box::new(RefCell::new(Node {
                    value,
                    left: None,
                    right: None,
                })));
                return;
            }
        }

        // If execution has reached here then the value must be >= to the value in the current
        // node.
        //
        // Not handling duplicate values for now, so assume that the value must be > than the
        // current node
        if let Some(ref right) = node.deref().borrow().deref().right {
            self.insert_recurse(right, value)
        } else {
            node.deref().borrow_mut().right = Some(Box::new(RefCell::new(Node {
                value,
                left: None,
                right: None,
            })));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Bst;
    use std::ops::Deref;

    #[test]
    fn insert_root_node() {
        let mut tree = Bst::new();
        let value = 5;
        tree.insert(value);
        assert!(tree.root.is_some());
        assert_eq!(tree.root.unwrap().borrow().value, value);
    }

    #[test]
    fn insert_two_nodes_one_right_child() {
        let mut tree = Bst::new();
        let root_value = 5;
        let right_child_value = 12;
        tree.insert(root_value);
        tree.insert(right_child_value);
        assert!(tree.root.is_some());
        assert_eq!(
            root_value,
            tree.root.as_ref().unwrap().borrow().deref().value
        );
        assert!(tree.root.as_ref().unwrap().borrow().deref().left.is_none());
        assert!(tree.root.as_ref().unwrap().borrow().deref().right.is_some());
        assert_eq!(
            right_child_value,
            tree.root
                .as_ref()
                .unwrap()
                .borrow()
                .deref()
                .right
                .as_ref()
                .unwrap()
                .borrow()
                .deref()
                .value
        );
    }

    #[test]
    fn insert_two_nodes_one_left_child() {
        let mut tree = Bst::new();
        let root_value = 5;
        let left_child_value = 2;
        tree.insert(root_value);
        tree.insert(left_child_value);
        assert!(tree.root.is_some());
        assert_eq!(
            root_value,
            tree.root.as_ref().unwrap().borrow().deref().value
        );
        assert!(tree.root.as_ref().unwrap().borrow().deref().right.is_none());
        assert!(tree.root.as_ref().unwrap().borrow().deref().left.is_some());
        assert_eq!(
            left_child_value,
            tree.root
                .as_ref()
                .unwrap()
                .borrow()
                .deref()
                .left
                .as_ref()
                .unwrap()
                .borrow()
                .deref()
                .value
        );
    }
}
