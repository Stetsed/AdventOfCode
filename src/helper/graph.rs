use std::collections::{HashMap, HashSet, VecDeque};
use thiserror::Error;
#[derive(Error, Debug)]
pub enum GraphError {
    #[error("Node {node:?} was within the queue but does not exist in the graph.")]
    InvalidGraph { node: String },
    #[error("No valid path could be found through the graph from {start:?} to {end:?}")]
    NoValidPath { start: String, end: String },
}

#[derive(Debug, Clone)]
pub struct Graph {
    pub nodes: HashMap<String, Node>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Node {
    id: String,
    connected_to: Vec<String>,
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            nodes: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn create_node<T>(&mut self, id: T, connected_to: Option<&[T]>)
    where
        T: Into<String> + std::clone::Clone,
    {
        self.nodes.insert(
            id.clone().into(),
            Node {
                id: id.into(),
                connected_to: if let Some(connected_to) = connected_to {
                    connected_to.iter().map(|x| x.to_owned().into()).collect()
                } else {
                    vec![]
                },
            },
        );
    }

    /// Function that takes a graph and turns it into a path from point A to point B using breadth
    /// first search, returns with
    /// the start and the goal itself at the beginning and the end.
    pub fn bfs(&self, start: &str, end: &str) -> Result<Vec<String>, GraphError> {
        // If the beginning and goal are the same place then we simply return
        if (start == end) {
            return Ok(vec![start.to_owned(), end.to_owned()]);
        }

        let mut visited = HashSet::new();
        let mut queue: VecDeque<Vec<&str>> = VecDeque::new();

        queue.push_back(vec![&start]);

        while let Some(path) = queue.pop_front() {
            let key = *path.last().unwrap();
            if let Some(node) = self.nodes.get(key) {
                if (visited.insert(key)) {
                    for neighbor in &node.connected_to {
                        if (!visited.contains(neighbor.as_str())) {
                            let mut path = path.clone();
                            path.push(neighbor);
                            if (*neighbor == end) {
                                let path_owned = path.iter().map(|s| s.to_string()).collect();
                                return Ok(path_owned);
                            }
                            queue.push_back(path.clone());
                        }
                    }
                }
            } else {
                return Err(GraphError::InvalidGraph {
                    node: path.last().unwrap().to_string(),
                });
            }
        }
        Err(GraphError::NoValidPath {
            start: start.to_string(),
            end: end.to_string(),
        })
    }

    /// Function that takes a graph and turns it into a path from point A to point B using depth
    /// first search, returns with
    /// the start and the goal itself at the beginning and the end.
    pub fn dfs(&self, start: &str, end: &str) -> Result<Vec<String>, GraphError> {
        // If the beginning and goal are the same place then we simply return
        if (start == end) {
            return Ok(vec![start.to_owned(), end.to_owned()]);
        }

        let mut visited = HashSet::new();
        let mut queue: Vec<Vec<&str>> = Vec::new();

        queue.push(vec![&start]);

        while let Some(path) = queue.pop() {
            let key = *path.last().unwrap();
            if let Some(node) = self.nodes.get(key) {
                if (visited.insert(key)) {
                    for neighbor in &node.connected_to {
                        if (!visited.contains(neighbor.as_str())) {
                            let mut path = path.clone();
                            path.push(neighbor);
                            if (*neighbor == end) {
                                let path_owned = path.iter().map(|s| s.to_string()).collect();
                                return Ok(path_owned);
                            }
                            queue.push(path.clone());
                        }
                    }
                }
            } else {
                return Err(GraphError::InvalidGraph {
                    node: path.last().unwrap().to_string(),
                });
            }
        }
        Err(GraphError::NoValidPath {
            start: start.to_string(),
            end: end.to_string(),
        })
    }
}

impl Node {
    pub fn new<T>(id: T, connections: Option<&[T]>) -> Self
    where
        T: Into<String> + std::clone::Clone,
    {
        Node {
            id: id.into(),
            connected_to: if let Some(connections) = connections {
                connections.iter().map(|x| x.clone().into()).collect()
            } else {
                vec![]
            },
        }
    }
}
