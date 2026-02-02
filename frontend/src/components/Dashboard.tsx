/**
 * Main Dashboard component
 *
 * Brings together all the pieces:
 * - Project selector
 * - Agent flow visualization
 * - Status bar
 */

import { Box, Paper, Typography, Alert, CircularProgress } from '@mui/material';
import { useProjects } from '../hooks/useProjects';
import { ProjectSelector } from './ProjectSelector';
import { AgentFlow } from './AgentFlow';
import { StatusBar } from './StatusBar';

export function Dashboard() {
  const {
    projects,
    selectedProject,
    selectedProjectId,
    selectProject,
    connectionStatus,
    isLoading,
    error,
    refresh,
  } = useProjects();

  return (
    <Box
      sx={{
        height: '100vh',
        display: 'flex',
        flexDirection: 'column',
        bgcolor: '#f5f5f5',
      }}
    >
      {/* Header */}
      <Paper
        elevation={2}
        sx={{
          p: 2,
          display: 'flex',
          alignItems: 'center',
          gap: 3,
          borderRadius: 0,
        }}
      >
        <Typography variant="h5" fontWeight="bold" sx={{ minWidth: 250 }}>
          Agent Visualizer
        </Typography>

        <Box sx={{ flexGrow: 1, maxWidth: 500 }}>
          <ProjectSelector
            projects={projects}
            selectedProjectId={selectedProjectId}
            onSelect={selectProject}
            disabled={isLoading}
          />
        </Box>

        <Box sx={{ flexGrow: 1 }} />

        <StatusBar
          connectionStatus={connectionStatus}
          onRefresh={refresh}
          lastUpdated={selectedProject?.lastUpdated}
        />
      </Paper>

      {/* Main Content */}
      <Box sx={{ flexGrow: 1, p: 2, overflow: 'hidden' }}>
        {/* Error Alert */}
        {error && (
          <Alert severity="error" sx={{ mb: 2 }}>
            {error}
          </Alert>
        )}

        {/* Loading State */}
        {isLoading && (
          <Box
            display="flex"
            alignItems="center"
            justifyContent="center"
            height="100%"
          >
            <CircularProgress />
          </Box>
        )}

        {/* No Projects State */}
        {!isLoading && projects.length === 0 && (
          <Box
            display="flex"
            flexDirection="column"
            alignItems="center"
            justifyContent="center"
            height="100%"
          >
            <Typography variant="h6" color="text.secondary" gutterBottom>
              No Projects Registered
            </Typography>
            <Typography color="text.secondary">
              Register a project using the API to see it here.
            </Typography>
            <Paper sx={{ p: 2, mt: 2, bgcolor: '#f9f9f9' }}>
              <Typography variant="body2" component="pre" fontFamily="monospace">
                {`curl -X POST http://localhost:3001/api/register \\
  -H "Content-Type: application/json" \\
  -d '{"name": "My Project", "path": "/path/to/project"}'`}
              </Typography>
            </Paper>
          </Box>
        )}

        {/* No Selection State */}
        {!isLoading && projects.length > 0 && !selectedProject && (
          <Box
            display="flex"
            alignItems="center"
            justifyContent="center"
            height="100%"
          >
            <Typography variant="h6" color="text.secondary">
              Select a project to view agent activity
            </Typography>
          </Box>
        )}

        {/* Agent Flow Visualization */}
        {selectedProject && (
          <Paper
            elevation={1}
            sx={{
              height: '100%',
              overflow: 'hidden',
              borderRadius: 2,
            }}
          >
            <AgentFlow project={selectedProject} />
          </Paper>
        )}
      </Box>

      {/* Footer */}
      <Paper
        elevation={2}
        sx={{
          p: 1,
          display: 'flex',
          justifyContent: 'center',
          borderRadius: 0,
        }}
      >
        <Typography variant="caption" color="text.secondary">
          {selectedProject
            ? `Viewing: ${selectedProject.project.name} • ${selectedProject.agents.length} agents`
            : `${projects.length} project(s) registered`}
        </Typography>
      </Paper>
    </Box>
  );
}
