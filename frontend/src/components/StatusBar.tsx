/**
 * Status bar showing connection status and controls
 */

import { Box, Chip, IconButton, Tooltip } from '@mui/material';
import {
  Wifi as WifiIcon,
  WifiOff as WifiOffIcon,
  Refresh as RefreshIcon,
  Circle as CircleIcon,
} from '@mui/icons-material';
import type { ConnectionStatus } from '../types';

interface StatusBarProps {
  connectionStatus: ConnectionStatus;
  onRefresh: () => void;
  lastUpdated?: string;
}

function getStatusConfig(status: ConnectionStatus) {
  switch (status) {
    case 'connected':
      return {
        label: 'Connected',
        color: 'success' as const,
        icon: <WifiIcon fontSize="small" />,
      };
    case 'connecting':
      return {
        label: 'Connecting...',
        color: 'warning' as const,
        icon: <CircleIcon fontSize="small" />,
      };
    case 'disconnected':
      return {
        label: 'Disconnected',
        color: 'default' as const,
        icon: <WifiOffIcon fontSize="small" />,
      };
    case 'error':
      return {
        label: 'Error',
        color: 'error' as const,
        icon: <WifiOffIcon fontSize="small" />,
      };
  }
}

export function StatusBar({
  connectionStatus,
  onRefresh,
  lastUpdated,
}: StatusBarProps) {
  const statusConfig = getStatusConfig(connectionStatus);

  return (
    <Box display="flex" alignItems="center" gap={2}>
      <Chip
        icon={statusConfig.icon}
        label={statusConfig.label}
        color={statusConfig.color}
        size="small"
        variant="outlined"
      />

      {lastUpdated && (
        <Chip
          label={`Last update: ${new Date(lastUpdated).toLocaleTimeString()}`}
          size="small"
          variant="outlined"
        />
      )}

      <Tooltip title="Refresh projects">
        <IconButton onClick={onRefresh} size="small">
          <RefreshIcon />
        </IconButton>
      </Tooltip>
    </Box>
  );
}
