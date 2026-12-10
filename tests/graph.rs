use advent_of_code::helper::graph::*;

#[test]
fn created_nodes() {
    let mut graph = Graph::new();

    graph.create_node("1", Some(&["2", "5"]));
    graph.create_node("2", Some(&["1", "3", "4"]));
    graph.create_node("3", Some(&["2", "4"]));
    graph.create_node("4", Some(&["1", "2", "3", "6"]));
    graph.create_node("5", Some(&["1", "6"]));
    graph.create_node("6", Some(&["4", "5"]));

    assert_eq!(6, graph.nodes.len());
    println!("{:?}", graph);
}

#[test]
fn added_nodes() {
    let mut graph = Graph::new();
    let node1 = Node::new("1", Some(&["2", "5"]));
    let node2 = Node::new("2", Some(&["1", "3", "4"]));
    let node3 = Node::new("3", Some(&["2", "4"]));
    let node4 = Node::new("4", Some(&["1", "2", "3", "6"]));
    let node5 = Node::new("5", Some(&["1", "6"]));
    let node6 = Node::new("6", Some(&["4", "5"]));
    graph.add_node(node1);
    graph.add_node(node2);
    graph.add_node(node3);
    graph.add_node(node4);
    graph.add_node(node5);
    graph.add_node(node6);

    assert_eq!(6, graph.nodes.len());
}

#[test]
fn breadth_first_search() {
    let mut graph = Graph::new();
    let node1 = Node::new("1", Some(&["2", "5"]));
    let node2 = Node::new("2", Some(&["1", "3", "4"]));
    let node3 = Node::new("3", Some(&["2", "4"]));
    let node4 = Node::new("4", Some(&["1", "2", "3", "6"]));
    let node5 = Node::new("5", Some(&["1", "6"]));
    let node6 = Node::new("6", Some(&["4", "5"]));
    graph.add_node(node1);
    graph.add_node(node2);
    graph.add_node(node3);
    graph.add_node(node4);
    graph.add_node(node5);
    graph.add_node(node6);

    let result1 = graph.bfs("1", "3").unwrap();
    let result1_expected = vec!["1", "2", "3"];
    let result2 = graph.bfs("2", "6").unwrap();
    let result2_expected = vec!["2", "4", "6"];

    assert_eq!(
        result1, result1_expected,
        "It was expected that to go between 1 and 3 the path would be {:?} but it was {:?}",
        result1_expected, result1
    );
    assert_eq!(
        result2, result2_expected,
        "It was expected that to go between 2 and 6 the path would be {:?} but it was {:?}",
        result2_expected, result2
    )
}

#[test]
fn depth_first_search() {
    let mut graph = Graph::new();
    let node1 = Node::new("1", Some(&["2", "5"]));
    let node2 = Node::new("2", Some(&["1", "3", "4"]));
    let node3 = Node::new("3", Some(&["2", "4"]));
    let node4 = Node::new("4", Some(&["1", "2", "3", "6"]));
    let node5 = Node::new("5", Some(&["1", "6"]));
    let node6 = Node::new("6", Some(&["4", "5"]));
    graph.add_node(node1);
    graph.add_node(node2);
    graph.add_node(node3);
    graph.add_node(node4);
    graph.add_node(node5);
    graph.add_node(node6);

    let result1 = graph.dfs("1", "3").unwrap();
    let result1_expected = vec!["1", "5", "6", "4", "3"];
    let result2 = graph.dfs("2", "6").unwrap();
    let result2_expected = vec!["2", "4", "6"];

    assert_eq!(
        result1, result1_expected,
        "It was expected that to go between 1 and 3 the path would be {:?} but it was {:?}",
        result1_expected, result1
    );
    assert_eq!(
        result2, result2_expected,
        "It was expected that to go between 2 and 6 the path would be {:?} but it was {:?}",
        result2_expected, result2
    )
}
