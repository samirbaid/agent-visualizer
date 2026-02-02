/**
 * Project selector dropdown component
 *
 * Displays a list of registered projects and allows selection
 */

import {
  FormControl,
  InputLabel,
  Select,
  MenuItem,
  Typography,
  Box,
  Chip,
} from '@mui/material';
import type { SelectChangeEvent } from '@mui/material';
import type { ProjectStatus } from '../types';

interface ProjectSelectorProps {
  projects: ProjectStatus[];
  selectedProjectId: string | null;
  onSelect: (projectId: string | null) => void;
  disabled?: boolean;
}

/**
 * Get the number of active agents in a project
 */
function getActiveAgentCount(project: ProjectStatus): number {
  return project.agents.filter((a) => a.status === 'active').length;
}

/**
 * Format the last updated time
 */
function formatLastUpdated(lastUpdated?: string): string {
  if (!lastUpdated) return 'Never';

  const date = new Date(lastUpdated);
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffSecs = Math.floor(diffMs / 1000);

  if (diffSecs < 60) return `${diffSecs}s ago`;
  if (diffSecs < 3600) return `${Math.floor(diffSecs / 60)}m ago`;
  if (diffSecs < 86400) return `${Math.floor(diffSecs / 3600)}h ago`;
  return date.toLocaleDateString();
}

export function ProjectSelector({
  projects,
  selectedProjectId,
  onSelect,
  disabled = false,
}: ProjectSelectorProps) {
  const handleChange = (event: SelectChangeEvent<string>) => {
    const value = event.target.value;
    onSelect(value === '' ? null : value);
  };

  return (
    <FormControl fullWidth disabled={disabled}>
      <InputLabel id="project-selector-label">Select Project</InputLabel>
      <Select
        labelId="project-selector-label"
        id="project-selector"
        value={selectedProjectId || ''}
        label="Select Project"
        onChange={handleChange}
      >
        <MenuItem value="">
          <em>None</em>
        </MenuItem>
        {projects.map((projectStatus) => {
          const { project } = projectStatus;
          const activeCount = getActiveAgentCount(projectStatus);
          const totalAgents = projectStatus.agents.length;

          return (
            <MenuItem key={project.id} value={project.id}>
              <Box
                display="flex"
                alignItems="center"
                justifyContent="space-between"
                width="100%"
              >
                <Box>
                  <Typography variant="body1">{project.name}</Typography>
                  <Typography variant="caption" color="text.secondary">
                    {project.path}
                  </Typography>
                </Box>
                <Box display="flex" gap={1} alignItems="center">
                  {totalAgents > 0 && (
                    <Chip
                      size="small"
                      label={`${activeCount}/${totalAgents} active`}
                      color={activeCount > 0 ? 'success' : 'default'}
                      variant="outlined"
                    />
                  )}
                  <Typography variant="caption" color="text.secondary">
                    {formatLastUpdated(projectStatus.lastUpdated)}
                  </Typography>
                </Box>
              </Box>
            </MenuItem>
          );
        })}
      </Select>
    </FormControl>
  );
}
