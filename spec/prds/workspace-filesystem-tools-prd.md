# Workspace Filesystem Tools & Agent Tool Execution PRD

## Overview
This document defines the requirements and architectural standards for workspace filesystem tools and agent tool execution within **Agent-As-Data (AAD)**. Workspace files are scoped and isolated at the **Bench** level (`/tmp/workspace/benches/<bench_id>`), allowing all threads in that bench to share and manipulate the same file tree. This PRD formalizes how native Rust tools and external MCP tools are defined, bound to Rig agents via the `Tool` trait and `AgentBuilder`, and executed in an autonomous multi-turn loop.

## Objectives
1. **Bench Workspace Scoping**: Filesystem directories are isolated per Bench at `/tmp/workspace/benches/<bench_id>`, providing a shared workspace for all threads operating within that bench.
2. **Conversational History & Thread Continuity**: Every message sent to an agent within a thread must provide the agent with the chronological conversational history of that thread. The agent must respond directly to the ongoing thread of conversation, interpreting and addressing the latest question in the context of prior messages, instructions, and tool outputs.
3. **Standardized Rig Tool Implementations**: Expose safe workspace filesystem tools (`read_file`, `write_file`, `replace_in_file`, `list_files`, `delete_file`, `rename_file`) implemented in accordance with Rig's `Tool` trait architecture and JSON schema definitions.
4. **Autonomous Multi-Turn Execution**: Leverage Rig's `AgentBuilder` multi-turn agent loop (`.tool(...)`, `.max_turns(...)`) so the model autonomously selects tools, executes functions, receives structured outputs or errors, self-corrects, and formulates final user responses.
5. **Self-Correcting Error Recovery**: Format all tool execution errors as informative, instructive feedback for the LLM rather than failing the prompt.
6. **Path Traversal Security**: Strictly enforce workspace containment to prevent any access outside `/tmp/workspace/benches/<bench_id>`.
7. **Persistent Action Tracking & Pre-Tool Cancellation**: Persist every run and its active phase (`thinking`, `executing_tool`) in PostgreSQL (`thread_runs`). Check cancellation status before dispatching any mutating tools and before persisting the final assistant response to prevent unwanted filesystem changes when cancelled by a user from another tab or pod.

---

## Agent Tool Execution Architecture

```mermaid
sequenceDiagram
    autonumber
    actor User as Workbench UI / Developer
    participant BE as AAD Webserver (threads.rs)
    participant DB as PostgreSQL (messages & thread_runs)
    participant Worker as Background Task (Tokio Worker)
    participant RigAgent as Rig Agent Loop (AgentBuilder)
    participant LLM as Ollama / Model Provider
    participant Tools as Rig Workspace Tools (Tool Trait)
    participant FS as Bench Workspace (/tmp/workspace/benches/bench_id)

    User->>BE: POST /api/v1/threads/{id}/messages (user message)
    BE->>DB: Insert user message into messages table
    BE->>DB: Insert active run into thread_runs (status: 'running', phase: 'thinking')
    BE->>Worker: Spawn background execution task (tokio::spawn)
    BE-->>User: 202 Accepted { message, run_id }
    Note over User,BE: Frontend tracks status via GET /threads/{id}/runs/active or SSE

    Worker->>DB: Query thread conversation history & bench working memory
    DB-->>Worker: Return history and context
    Worker->>RigAgent: Build agent with history context & dispatch prompt(user_content)
    RigAgent->>LLM: Dispatches Preamble + Conversational History + Tool Schemas
    
    loop Multi-Turn Tool Execution Loop (up to max_turns)
        LLM-->>RigAgent: Tool Call Request (e.g. write_file, read_file)
        
        Note over Worker,DB: Pre-Tool Cancellation Checkpoint
        Worker->>DB: SELECT status FROM thread_runs WHERE id = $run_id
        alt Status is 'cancelled'
            Worker->>DB: INSERT INTO messages (thread_id, role, content) VALUES ($id, 'system', '[Action cancelled by user]')
            Worker->>DB: UPDATE thread_runs SET current_phase = 'cancelled', updated_at = NOW()
            Note over Worker: Abort immediately without invoking Tool::call!
        else Status is 'running'
            Worker->>DB: UPDATE thread_runs SET current_phase = 'executing_tool', active_tool_name = 'write_file'
            RigAgent->>Tools: Tool::call(args)
            Tools->>FS: Safe Path Sanitization & File I/O
            FS-->>Tools: File Content / Directory Listing / Error
            Tools-->>RigAgent: Tool Result Payload / Feedback
            RigAgent->>LLM: Tool Result Feedback
            Worker->>DB: UPDATE thread_runs SET current_phase = 'thinking', active_tool_name = NULL
        end
    end

    alt Run was not cancelled
        LLM-->>RigAgent: Final Response Text answering conversation
        RigAgent-->>Worker: Returns Assistant Message
        Worker->>DB: Insert assistant message into messages
        Worker->>DB: Update thread_runs (status: 'completed', phase: 'completed')
    end
```

---

## Core Features & Tool Specifications

### 1. Workspace Lifecycle & Isolation
- **Directory Scaffolding**: Upon creation of a `Bench` (or lazy access by a scoped `Thread`), the system automatically provisions `/tmp/workspace/benches/<bench_id>`.
- **Idempotency**: Directory creation must be idempotent (`create_dir_all`).
- **Security Boundary**: All file operations must be validated against `resolve_safe_path` to guarantee canonical paths strictly begin with `/tmp/workspace/benches/<bench_id>/`. Path traversal attempts (`..`, symlink escapes, absolute paths) must be rejected with `PermissionDenied`.

### 2. Filesystem Tool Interfaces (`Tool` Trait)

All workspace tools must implement Rig's `rig_core::tool::Tool` trait with typed arguments, JSON schema definitions, and model-oriented descriptions.

| Tool Name | Arguments | Description | Output |
|---|---|---|---|
| `list_files` | `dir_path: Option<String>` | Lists files and subdirectories under the workspace path. | `ListFilesOutput { files: Vec<String> }` |
| `read_file` | `filepath: String` | Reads text content of a file relative to workspace root. | `ReadFileOutput { content: String }` |
| `write_file` | `filepath: String, content: String` | Creates or overwrites a file; automatically scaffolds parent folders. | `WriteFileOutput { success: bool, message: String }` |
| `replace_in_file` | `filepath: String, search_string: String, replace_string: String` | Targeted search-and-replace for modifying specific blocks. | `ReplaceInFileOutput { success: bool, message: String }` |
| `delete_file` | `filepath: String` | Deletes a specified file or directory. | `DeleteFileOutput { success: bool, message: String }` |
| `rename_file` | `filepath: String, new_filepath: String` | Renames or moves a file/directory within workspace. | `RenameFileOutput { success: bool, message: String }` |

### 3. Agent Integration & Execution Loop

```mermaid
flowchart TD
    A[Incoming User Thread Message] --> B[Fetch Prior Thread Message History]
    B --> C[Initialize Ollama / LLM Client]
    C --> D[Scaffold Rig Agent with Preamble]
    D --> E[Attach Workspace Tools via .tool]
    E --> F[Configure Turn Budget via .max_turns]
    F --> G[Dispatch Multi-Turn Prompt with Conversation History]
    G --> H{Model Requests Tool?}
    H -->|Yes| I[Execute Tool Function]
    I --> J{Execution Success?}
    J -->|Success| K[Feed Serialized Output to Model]
    J -->|Failure / Invalid Input| L[Feed Instructive Error Message to Model for Self-Correction]
    K --> G
    L --> G
    H -->|No / Complete| M[Persist Assistant Message to Database]
    M --> N[Refresh Workbench UI State]
```

#### Best Practices for Rig Tool Attachment & Prompting:
1. **`AgentBuilder` Attachment**:
   ```rust
   let agent = client
       .agent(&config.llm.model)
       .preamble("You are a workspace assistant operating within an isolated developer workspace directory.")
       .tool(ListFilesTool { bench_id })
       .tool(ReadFileTool { bench_id })
       .tool(WriteFileTool { bench_id })
       .tool(ReplaceInFileTool { bench_id })
       .tool(DeleteFileTool { bench_id })
       .tool(RenameFileTool { bench_id })
       .max_turns(5)
       .build();
   ```
2. **Multi-Turn Conversational History & Rig `with_history` Pattern**:
   - For every incoming user message, retrieve previous thread messages (`ORDER BY created_at ASC`) from the database.
   - Construct structured `rig::completion::Message` turns (`Message::user(...)`, `Message::assistant(...)`).
   - Dispatch the conversational turn using Rig's first-class `agent.prompt(user_content).with_history(history).await?` pattern rather than packing unstructured string transcripts into a single completion prompt.
   - The agent must interpret and respond to the specific thread of conversation, answering questions, addressing instructions, and adapting its actions based on cumulative context.
3. **Autonomous Tool Execution Loop via Rig `Agent`**:
   - The agent must be constructed via Rig's `AgentBuilder` (`client.agent(model).preamble(...).tool(...).build()`).
   - The agent must autonomously execute the tool call loop: when the LLM outputs a tool call (e.g. `list_files`, `read_file`), Rig automatically invokes the tool, captures the output, appends the tool result to the prompt context, and prompts the model again until the model returns a final textual answer to the user. Raw JSON tool-call representations must never be sent to the user as final assistant messages.
   - **Model Output Normalization**: When open-weight models (e.g. Qwen2.5-Coder via Ollama) emit tool invocations formatted as JSON or XML tags (e.g. `{"name": "list_files", "arguments": {...}}`) in the assistant message content rather than through native provider tool call envelopes, the execution pipeline must normalize and detect this payload, execute the corresponding tool against the workspace, append the tool result to the conversation context, and prompt the model for the final human-readable response.
4. **Turn Budgeting & Adaptive Timeout**:
   - Configure `.max_turns(5)` (or higher) to give the model headroom to call multiple tools sequentially.
   - Configure execution timeouts respecting `config.llm.timeout` without artificial clamps that prematurely abort live model inference.
5. **Instructive Error Feedback & Explicit Failure (Zero Silent Fallback)**:
   - When a tool fails (e.g. file does not exist), return clear contextual guidance (e.g. `File 'notes.txt' not found. Available workspace files are: ['todo.md', 'draft.txt']`) so the model can adjust arguments on the next turn.
   - If the LLM service is unreachable or returns an error, surface an explicit error status and telemetry log to the caller rather than silently falling back to synthetic responses.
6. **Structured Tool Execution Presentation (No Raw JSON Dumps)**:
   - Tool execution results returned to the user must never dump raw, unformatted JSON blocks (e.g. ```` ```json {"success": true, ...} ``` ````).
   - Structured tool outputs (such as `{ "success": bool, "message": String }` from `write_file`, `replace_in_file`, `delete_file`, `rename_file`, `update_bench_memory`) must be clearly articulated with their execution status and message.
   - **UI Tool Execution Cards (Option C)**: The Workbench frontend must parse and identify tool execution responses, rendering a dedicated, high-polish **Tool Execution Card** featuring:
     - Tool name identifier and icon.
     - Semantic status badge (e.g. green `Success` or red `Failed`).
     - Clear, human-readable outcome message.
     - Backwards compatibility with historical tool execution message formats in existing threads.
7. **Distributed Cancellation & Mutating Tool Safeguards**:
   - Before executing *any* mutating workspace tool (`write_file`, `replace_in_file`, `delete_file`, `rename_file`) and before committing the assistant's final response, check `SELECT status FROM thread_runs WHERE id = $run_id`.
   - If `status == 'cancelled'`, immediately abort execution without modifying the filesystem or memory, append a standardized system message `[Action cancelled by user]` to `messages`, set `thread_runs.current_phase = 'cancelled'`, and terminate the loop cleanly.
   - This database-coordinated cancellation model enables horizontally scaled pods to stop in-flight actions reliably without pod-affinity or cross-pod signal handling.
8. **Strict File State Verification**:
   - The system prompt MUST instruct the model that files can be modified outside the chat by the user or other processes.
   - The model MUST ALWAYS use the `read_file` tool when asked about file contents, rather than relying on its conversation history or memory, to ensure the user receives the current state of the file.

### 4. Advanced Tool Capabilities (Roadmap)
- **Tool-RAG (`ToolEmbedding`)**: For agents with large tool catalogs (e.g. tools, skills, database queries), implement `ToolEmbedding` to retrieve only the top `N` relevant tools via vector similarity (`.dynamic_tools(n, index, toolset)`).
- **Model Context Protocol (MCP)**: Attach external tool servers dynamically using `AgentBuilder::rmcp_tool(...)` / `ToolServerHandle`.
- **Tool Servers**: Run high-throughput or shared mutable tools in isolated Tokio tasks via `ToolServer`.

---

## Related Specifications
- [09-backend-modular-architecture-spec.md](../specs/09-backend-modular-architecture-spec.md): Modular router and webserver architecture.
- [10-workbench-spec.md](../specs/10-workbench-spec.md): Workbench UI file management and chat integration.
- [Master PRD](./agent-as-data-prd.md): Core platform capabilities and execution engine.

