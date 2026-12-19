-- Drop tables that belonged to features removed from STerm (AI conversations,
-- MCP, Warp Drive / cloud objects, SSH manager, env var collections, workflows
-- panes, sync meta). Child tables are dropped before the tables they reference.
-- Pane tables of removed pane kinds:
DROP TABLE IF EXISTS env_var_collection_panes;
DROP TABLE IF EXISTS workflow_panes;
DROP TABLE IF EXISTS ai_memory_panes;
DROP TABLE IF EXISTS ai_document_panes;
DROP TABLE IF EXISTS mcp_server_panes;
DROP TABLE IF EXISTS ambient_agent_panes;
-- AI / MCP:
DROP TABLE IF EXISTS active_mcp_servers;
DROP TABLE IF EXISTS mcp_environment_variables;
DROP TABLE IF EXISTS mcp_server_installations;
DROP TABLE IF EXISTS agent_tasks;
DROP TABLE IF EXISTS agent_conversations;
DROP TABLE IF EXISTS ai_queries;
DROP TABLE IF EXISTS project_rules;
-- Cloud objects (object_permissions references object_metadata):
DROP TABLE IF EXISTS object_permissions;
DROP TABLE IF EXISTS object_metadata;
DROP TABLE IF EXISTS object_actions;
DROP TABLE IF EXISTS cloud_objects_refreshes;
DROP TABLE IF EXISTS generic_string_objects;
DROP TABLE IF EXISTS sync_meta;
-- SSH manager (ssh_servers references ssh_nodes):
DROP TABLE IF EXISTS ssh_servers;
DROP TABLE IF EXISTS ssh_nodes;
