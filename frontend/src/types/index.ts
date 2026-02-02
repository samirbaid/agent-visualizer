/**
 * TypeScript type definitions for the Agent Visualizer
 *
 * These types mirror the Rust backend models to ensure type safety
 * across the full stack.
 */

// ============================================
// AGENT TYPES
// ============================================

/**
 * Possible states an agent can be in
 */
export type AgentStatus = 'idle' | 'active' | 'waiting' | 'completed' | 'error';

/**
 * Status of communication between agents
 */
export type CommunicationStatus = 'active' | 'idle';

/**
 * Represents a single agent in a project
 */
export interface Agent {
  /** Unique identifier (e.g., "pm-agent") */
  id: string;

  /** Human-readable name (e.g., "Product Manager") */
  name: string;

  /** Current status */
  status: AgentStatus;

  /** What the agent is currently working on */
  currentTask?: string;

  /** Progress percentage (0-100) */
  progress?: number;

  /** Additional properties (model, ephemeral, etc.) */
  properties: Record<string, unknown>;

  /** When this agent started its current task */
  startedAt?: string;
}

// ============================================
// COMMUNICATION TYPES
// ============================================

/**
 * Represents communication/handoff between two agents
 */
export interface Communication {
  /** Source agent ID */
  from: string;

  /** Destination agent ID */
  to: string;

  /** Is communication currently happening? */
  status: CommunicationStatus;

  /** Last message passed between agents */
  lastMessage?: string;

  /** When this communication last occurred */
  timestamp?: string;
}

// ============================================
// WORKFLOW TYPES
// ============================================

/**
 * Describes the workflow pattern and agent connections
 */
export interface Workflow {
  /** Pattern type: "sequential", "parallel", "hybrid" */
  pattern: string;

  /** Edges define connections: [["agent-1", "agent-2"], ...] */
  edges: [string, string][];

  /** Current phase of the workflow */
  currentPhase?: string;

  /** Completed phases */
  completedPhases: string[];

  /** Pending phases */
  pendingPhases: string[];
}

// ============================================
// PROJECT TYPES
// ============================================

/**
 * Core project information
 */
export interface ProjectInfo {
  /** Unique project identifier */
  id: string;

  /** Human-readable project name */
  name: string;

  /** File system path to the project */
  path: string;

  /** When the project was registered */
  registeredAt?: string;
}

/**
 * Complete project status including all agents and communications
 */
export interface ProjectStatus {
  /** Project information */
  project: ProjectInfo;

  /** All agents in this project */
  agents: Agent[];

  /** Communications between agents */
  communications: Communication[];

  /** Workflow definition */
  workflow?: Workflow;

  /** When this status was last updated */
  lastUpdated?: string;
}

// ============================================
// API RESPONSE TYPES
// ============================================

/**
 * Generic API response wrapper
 */
export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

// ============================================
// WEBSOCKET MESSAGE TYPES
// ============================================

/**
 * Base WebSocket message with type discriminator
 */
export type WsMessage =
  | { type: 'project_updated'; project: ProjectStatus }
  | { type: 'project_registered'; project: ProjectInfo }
  | { type: 'project_unregistered'; project_id: string }
  | { type: 'initial_state'; projects: ProjectStatus[] }
  | { type: 'error'; message: string };

// ============================================
// REACT FLOW TYPES
// ============================================

/**
 * Data passed to custom agent nodes in React Flow
 */
export interface AgentNodeData extends Record<string, unknown> {
  agent: Agent;
  isActive: boolean;
}

/**
 * Data passed to custom edges in React Flow
 */
export interface CommunicationEdgeData {
  communication?: Communication;
  isActive: boolean;
}

// ============================================
// UI STATE TYPES
// ============================================

/**
 * WebSocket connection status
 */
export type ConnectionStatus = 'connecting' | 'connected' | 'disconnected' | 'error';

/**
 * Application state
 */
export interface AppState {
  /** All registered projects */
  projects: ProjectStatus[];

  /** Currently selected project ID */
  selectedProjectId: string | null;

  /** WebSocket connection status */
  connectionStatus: ConnectionStatus;

  /** Any error message to display */
  error: string | null;
}
