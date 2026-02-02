/**
 * Custom React Flow node for displaying an agent
 *
 * Features:
 * - Visual status indicator (color-coded)
 * - Collapsible properties panel
 * - Current task display
 * - Progress indicator
 */

import { memo, useState } from 'react';
import { Handle, Position } from '@xyflow/react';
import type { NodeProps } from '@xyflow/react';
import {
  Card,
  CardContent,
  Typography,
  Collapse,
  IconButton,
  Box,
  LinearProgress,
  Chip,
} from '@mui/material';
import {
  ExpandMore as ExpandMoreIcon,
  ExpandLess as ExpandLessIcon,
  Person as PersonIcon,
  Code as CodeIcon,
  BugReport as BugReportIcon,
  Architecture as ArchitectureIcon,
  DesignServices as DesignIcon,
} from '@mui/icons-material';
import type { AgentNodeData, AgentStatus } from '../types';

/**
 * Get the color for an agent status
 */
function getStatusColor(status: AgentStatus): string {
  switch (status) {
    case 'active':
      return '#4caf50'; // Green
    case 'waiting':
      return '#ff9800'; // Orange
    case 'completed':
      return '#2196f3'; // Blue
    case 'error':
      return '#f44336'; // Red
    case 'idle':
    default:
      return '#9e9e9e'; // Grey
  }
}

/**
 * Get icon for agent based on name
 */
function getAgentIcon(name: string) {
  const lowerName = name.toLowerCase();
  if (lowerName.includes('developer') || lowerName.includes('dev')) {
    return <CodeIcon />;
  }
  if (lowerName.includes('tester') || lowerName.includes('test')) {
    return <BugReportIcon />;
  }
  if (lowerName.includes('architect')) {
    return <ArchitectureIcon />;
  }
  if (lowerName.includes('designer') || lowerName.includes('ui')) {
    return <DesignIcon />;
  }
  return <PersonIcon />;
}

/**
 * Custom node component for React Flow
 */
function AgentNodeComponent({ data }: NodeProps) {
  const { agent, isActive } = data as AgentNodeData;
  const [expanded, setExpanded] = useState(false);

  const statusColor = getStatusColor(agent.status);
  const hasProperties = Object.keys(agent.properties).length > 0;

  return (
    <>
      {/* Input handle (left side) */}
      <Handle
        type="target"
        position={Position.Left}
        style={{
          background: statusColor,
          width: 10,
          height: 10,
        }}
      />

      <Card
        sx={{
          minWidth: 200,
          maxWidth: 280,
          border: isActive ? `3px solid ${statusColor}` : '1px solid #e0e0e0',
          boxShadow: isActive ? `0 0 20px ${statusColor}40` : 1,
          transition: 'all 0.3s ease',
          animation: agent.status === 'active' ? 'pulse 2s infinite' : 'none',
          '@keyframes pulse': {
            '0%': { boxShadow: `0 0 5px ${statusColor}40` },
            '50%': { boxShadow: `0 0 20px ${statusColor}60` },
            '100%': { boxShadow: `0 0 5px ${statusColor}40` },
          },
        }}
      >
        <CardContent sx={{ p: 1.5, '&:last-child': { pb: 1.5 } }}>
          {/* Header: Icon, Name, Status */}
          <Box display="flex" alignItems="center" gap={1}>
            <Box sx={{ color: statusColor }}>{getAgentIcon(agent.name)}</Box>
            <Typography variant="subtitle1" fontWeight="bold" sx={{ flexGrow: 1 }}>
              {agent.name}
            </Typography>
            <Chip
              label={agent.status}
              size="small"
              sx={{
                backgroundColor: statusColor,
                color: 'white',
                fontWeight: 'bold',
                fontSize: '0.7rem',
              }}
            />
          </Box>

          {/* Current Task */}
          {agent.currentTask && (
            <Typography
              variant="body2"
              color="text.secondary"
              sx={{
                mt: 1,
                fontStyle: 'italic',
                overflow: 'hidden',
                textOverflow: 'ellipsis',
                display: '-webkit-box',
                WebkitLineClamp: 2,
                WebkitBoxOrient: 'vertical',
              }}
            >
              {agent.currentTask}
            </Typography>
          )}

          {/* Progress Bar */}
          {agent.progress !== undefined && agent.status === 'active' && (
            <Box sx={{ mt: 1 }}>
              <LinearProgress
                variant="determinate"
                value={agent.progress}
                sx={{
                  height: 6,
                  borderRadius: 3,
                  backgroundColor: '#e0e0e0',
                  '& .MuiLinearProgress-bar': {
                    backgroundColor: statusColor,
                  },
                }}
              />
              <Typography variant="caption" color="text.secondary">
                {agent.progress}%
              </Typography>
            </Box>
          )}

          {/* Expandable Properties */}
          {hasProperties && (
            <>
              <Box
                display="flex"
                alignItems="center"
                justifyContent="center"
                sx={{ mt: 1 }}
              >
                <IconButton
                  size="small"
                  onClick={() => setExpanded(!expanded)}
                  sx={{ p: 0.5 }}
                >
                  {expanded ? (
                    <ExpandLessIcon fontSize="small" />
                  ) : (
                    <ExpandMoreIcon fontSize="small" />
                  )}
                </IconButton>
              </Box>

              <Collapse in={expanded}>
                <Box sx={{ mt: 1, pt: 1, borderTop: '1px solid #e0e0e0' }}>
                  {Object.entries(agent.properties).map(([key, value]) => (
                    <Box
                      key={key}
                      display="flex"
                      justifyContent="space-between"
                      sx={{ mb: 0.5 }}
                    >
                      <Typography variant="caption" color="text.secondary">
                        {key}:
                      </Typography>
                      <Typography variant="caption" fontWeight="medium">
                        {String(value)}
                      </Typography>
                    </Box>
                  ))}
                </Box>
              </Collapse>
            </>
          )}
        </CardContent>
      </Card>

      {/* Output handle (right side) */}
      <Handle
        type="source"
        position={Position.Right}
        style={{
          background: statusColor,
          width: 10,
          height: 10,
        }}
      />
    </>
  );
}

// Memoize to prevent unnecessary re-renders
export const AgentNode = memo(AgentNodeComponent);
