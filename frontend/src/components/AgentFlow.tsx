/**
 * React Flow container for visualizing agent workflow
 *
 * This component:
 * - Converts project data into React Flow nodes and edges
 * - Handles layout calculation
 * - Renders the interactive flow diagram
 */

import { useMemo, useEffect } from 'react';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  ConnectionMode,
  useNodesState,
  useEdgesState,
} from '@xyflow/react';
import type { Node, Edge } from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { Box, Typography } from '@mui/material';
import { AgentNode } from './AgentNode';
import type { ProjectStatus, AgentNodeData, Agent } from '../types';

// Register custom node types
const nodeTypes = {
  agent: AgentNode,
};

interface AgentFlowProps {
  project: ProjectStatus;
}

/**
 * Calculate node positions based on workflow edges
 * Uses a simple left-to-right layout
 */
function calculateLayout(
  agents: Agent[],
  edges: [string, string][]
): Map<string, { x: number; y: number }> {
  const positions = new Map<string, { x: number; y: number }>();

  // Build adjacency list
  const outgoing = new Map<string, string[]>();
  const incoming = new Map<string, string[]>();

  agents.forEach((agent) => {
    outgoing.set(agent.id, []);
    incoming.set(agent.id, []);
  });

  edges.forEach(([from, to]) => {
    outgoing.get(from)?.push(to);
    incoming.get(to)?.push(from);
  });

  // Find root nodes (no incoming edges)
  const roots = agents.filter(
    (agent) => (incoming.get(agent.id)?.length || 0) === 0
  );

  // BFS to assign levels
  const levels = new Map<string, number>();
  const queue = roots.map((r) => r.id);
  roots.forEach((r) => levels.set(r.id, 0));

  while (queue.length > 0) {
    const current = queue.shift()!;
    const currentLevel = levels.get(current) || 0;

    outgoing.get(current)?.forEach((next) => {
      if (!levels.has(next)) {
        levels.set(next, currentLevel + 1);
        queue.push(next);
      }
    });
  }

  // Assign positions based on levels
  const levelCounts = new Map<number, number>();
  const NODE_WIDTH = 250;
  const NODE_HEIGHT = 150;
  const HORIZONTAL_GAP = 100;
  const VERTICAL_GAP = 50;

  agents.forEach((agent) => {
    const level = levels.get(agent.id) || 0;
    const countAtLevel = levelCounts.get(level) || 0;
    levelCounts.set(level, countAtLevel + 1);

    positions.set(agent.id, {
      x: level * (NODE_WIDTH + HORIZONTAL_GAP),
      y: countAtLevel * (NODE_HEIGHT + VERTICAL_GAP),
    });
  });

  return positions;
}

/**
 * Check if communication between two agents is active
 */
function isCommunicationActive(
  project: ProjectStatus,
  fromId: string,
  toId: string
): boolean {
  const comm = project.communications.find(
    (c) => c.from === fromId && c.to === toId
  );
  return comm?.status === 'active';
}

export function AgentFlow({ project }: AgentFlowProps) {
  // Convert project data to React Flow format
  const { initialNodes, initialEdges } = useMemo(() => {
    const agents = project.agents;
    const workflowEdges = project.workflow?.edges || [];

    // Calculate positions
    const positions = calculateLayout(agents, workflowEdges);

    // Create nodes
    const nodes: Node[] = agents.map((agent) => {
      const position = positions.get(agent.id) || { x: 0, y: 0 };
      const isActive = agent.status === 'active';

      const data: AgentNodeData = {
        agent,
        isActive,
      };

      return {
        id: agent.id,
        type: 'agent',
        position,
        data,
      };
    });

    // Create edges
    const edges: Edge[] = workflowEdges.map(([from, to], index) => {
      const isActive = isCommunicationActive(project, from, to);

      return {
        id: `${from}-${to}-${index}`,
        source: from,
        target: to,
        animated: isActive,
        style: {
          stroke: isActive ? '#4caf50' : '#9e9e9e',
          strokeWidth: isActive ? 3 : 2,
        },
        labelStyle: { fill: '#666', fontWeight: 700 },
        label: isActive ? 'active' : undefined,
      };
    });

    return { initialNodes: nodes, initialEdges: edges };
  }, [project]);

  // React Flow state
  const [nodes, setNodes, onNodesChange] = useNodesState(initialNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState(initialEdges);

  // Update nodes and edges when project changes
  useEffect(() => {
    setNodes(initialNodes);
    setEdges(initialEdges);
  }, [initialNodes, initialEdges, setNodes, setEdges]);

  // Empty state
  if (project.agents.length === 0) {
    return (
      <Box
        display="flex"
        alignItems="center"
        justifyContent="center"
        height="100%"
        bgcolor="#f5f5f5"
      >
        <Typography color="text.secondary">
          No agents registered for this project
        </Typography>
      </Box>
    );
  }

  return (
    <Box sx={{ width: '100%', height: '100%' }}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        nodeTypes={nodeTypes}
        connectionMode={ConnectionMode.Loose}
        fitView
        fitViewOptions={{ padding: 0.2 }}
        minZoom={0.5}
        maxZoom={2}
      >
        <Background color="#e0e0e0" gap={20} />
        <Controls />
        <MiniMap
          nodeColor={(node) => {
            const data = node.data as AgentNodeData;
            if (data?.agent?.status === 'active') return '#4caf50';
            if (data?.agent?.status === 'error') return '#f44336';
            return '#9e9e9e';
          }}
          maskColor="rgba(0, 0, 0, 0.1)"
        />
      </ReactFlow>
    </Box>
  );
}
