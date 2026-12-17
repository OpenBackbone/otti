SELECT change_nodes.change_id, change_nodes.node_id, change_nodes.touch_text
FROM change_nodes
JOIN changes ON changes.id = change_nodes.change_id
WHERE changes.state = 'open'
ORDER BY change_nodes.change_id, change_nodes.touch_text
