# CLAUDE.md

This file provides guidance to Claude Code when working with this repository.

## Project Overview

**Name**: Agentic Work Visualizer
**Purpose**: Real-time dashboard to monitor and visualize agent activity across multiple agentic projects
**End User**: Developers managing multi-agent coding projects

### Core Features
- Project registry where agentic projects register themselves
- Real-time agent status monitoring (active/idle/waiting/error)
- UML-style visualization with React Flow
- Collapsible agent nodes showing properties (model, ephemeral, etc.)
- Animated arrows showing active communication between agents
- Historical data tracking via TimeSeries DB

## Tech Stack

| Layer | Technology | Purpose |
|-------|------------|---------|
| Frontend | React 18 + Vite | UI framework |
| Visualization | React Flow | UML-style node graph |
| Styling | Tailwind CSS | Utility-first CSS |
| Backend | Rust + Axum | REST API + WebSocket server |
| Async Runtime | Tokio | Async Rust runtime |
| KV Store | sled | Embedded key-value store for registry |
| TimeSeries DB | QuestDB | Historical agent activity tracking |
| Real-time | WebSocket | Live updates to dashboard |

## Project Structure

```
agenticWorkVisualization/
├── CLAUDE.md                 # This file
├── agents/                   # Agent definitions for building this project
│   ├── orchestration.md      # Workflow rules
│   ├── architect.md          # System design agent
│   ├── backend_developer.md  # Rust backend agent
│   ├── frontend_developer.md # React frontend agent
│   └── tester.md             # Testing agent
├── backend/                  # Rust backend service
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── api/              # REST endpoints
│       ├── ws/               # WebSocket handlers
│       ├── db/               # Database layer (sled)
│       └── models/           # Data structures
├── frontend/                 # React dashboard
│   ├── package.json
│   └── src/
│       ├── components/       # React components
│       ├── hooks/            # Custom hooks (useWebSocket, etc.)
│       └── types/            # TypeScript types
└── sdk/                      # SDK for projects to register/report
    └── agent-visualizer-sdk/ # Rust SDK crate
```

## Agent System

This project uses a multi-agent system to build itself:

| Agent | Role | Checkpoint |
|-------|------|------------|
| Architect | Design system components and APIs | Yes - user approval |
| Backend Developer | Implement Rust/Axum backend | No |
| Frontend Developer | Implement React dashboard | No |
| Tester | Write and run tests | No |
| Code Reviewer | Review PRs and code quality | Yes - before merge |

See `agents/orchestration.md` for workflow rules.

## Commands

### Backend (Rust)
```bash
cd backend
cargo build              # Build the project
cargo run                # Run the server (default: localhost:3001)
cargo test               # Run tests
cargo clippy             # Lint
cargo fmt                # Format code
```

### Frontend (React)
```bash
cd frontend
npm install              # Install dependencies
npm run dev              # Start dev server (default: localhost:5173)
npm run build            # Production build
npm run test             # Run tests
npm run lint             # Lint
```

### Full Stack
```bash
# Terminal 1: Start backend
cd backend && cargo run

# Terminal 2: Start frontend
cd frontend && npm run dev

# Terminal 3: Start QuestDB (if using Docker)
docker run -p 9000:9000 -p 8812:8812 questdb/questdb
```

## API Endpoints

### REST API (Backend)

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/register` | Register a new project |
| POST | `/api/status` | Update project/agent status |
| GET | `/api/projects` | List all registered projects |
| GET | `/api/projects/:id` | Get project details |
| DELETE | `/api/projects/:id` | Unregister a project |

### WebSocket

| Endpoint | Description |
|----------|-------------|
| `/ws/live` | Subscribe to real-time updates |

## Status Protocol

Projects report status using this JSON schema:

```json
{
  "project": {
    "id": "uuid",
    "name": "Project Name",
    "path": "/path/to/project"
  },
  "agents": [
    {
      "id": "agent-id",
      "name": "Agent Name",
      "status": "idle | active | waiting | completed | error",
      "currentTask": "Description of current work",
      "properties": {
        "model": "claude-sonnet-4",
        "ephemeral": false
      }
    }
  ],
  "communications": [
    {
      "from": "agent-id-1",
      "to": "agent-id-2",
      "status": "active | idle",
      "lastMessage": "Handoff message"
    }
  ],
  "workflow": {
    "pattern": "sequential | parallel | hybrid",
    "edges": [["agent-1", "agent-2"], ["agent-2", "agent-3"]]
  }
}
```

## SDK Usage (Rust)

Other Rust projects can use the SDK to register and report status:

```rust
use agent_visualizer_sdk::{VisualizerClient, AgentBuilder, AgentStatus, WorkflowBuilder};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to the visualizer
    let client = VisualizerClient::new("http://localhost:3001");

    // Register your project
    let project_id = client.register("My Agentic Project", "/path/to/project").await?;

    // Define workflow
    let workflow = WorkflowBuilder::sequential(&["pm", "dev", "tester"]).build();
    client.set_workflow(&project_id, workflow).await?;

    // Update agent status
    let pm = AgentBuilder::new("pm", "Product Manager")
        .status(AgentStatus::Active)
        .task("Writing requirements")
        .progress(50)
        .property("model", "claude-sonnet-4")
        .build();

    client.update_agent(&project_id, pm).await?;

    Ok(())
}
```

Add to your project's Cargo.toml:
```toml
[dependencies]
agent-visualizer-sdk = { path = "../path/to/sdk/agent-visualizer-sdk" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

## Development Guidelines

- **Rust**: Follow Rust idioms, use `Result` for error handling, leverage the type system
- **React**: Functional components with hooks, TypeScript for type safety
- **Testing**: Write tests for API endpoints and critical UI components
- **Real-time**: Use WebSocket for live updates, avoid polling where possible
