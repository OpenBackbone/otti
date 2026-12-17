SELECT change_id, node_id, touch_text
FROM change_nodes
WHERE change_id = ?1
ORDER BY touch_text
