/**
 * Custom hook for managing project data
 *
 * This hook:
 * - Fetches initial project list from API
 * - Subscribes to real-time updates via WebSocket
 * - Provides methods for selecting projects
 *
 * ## Usage:
 * ```tsx
 * const {
 *   projects,
 *   selectedProject,
 *   selectProject,
 *   connectionStatus
 * } = useProjects();
 * ```
 */

import { useState, useEffect, useCallback, useMemo } from 'react';
import { useWebSocket } from './useWebSocket';
import type { ProjectStatus, ConnectionStatus, ApiResponse } from '../types';

// API base URL - can be configured via environment variable
const API_BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:3001';
const WS_URL = import.meta.env.VITE_WS_URL || 'ws://localhost:3001/ws/live';

interface UseProjectsReturn {
  /** All registered projects */
  projects: ProjectStatus[];

  /** Currently selected project (full status) */
  selectedProject: ProjectStatus | null;

  /** Currently selected project ID */
  selectedProjectId: string | null;

  /** Select a project by ID */
  selectProject: (id: string | null) => void;

  /** WebSocket connection status */
  connectionStatus: ConnectionStatus;

  /** Loading state */
  isLoading: boolean;

  /** Error message */
  error: string | null;

  /** Refresh projects from API */
  refresh: () => Promise<void>;
}

export function useProjects(): UseProjectsReturn {
  // State
  const [projects, setProjects] = useState<ProjectStatus[]>([]);
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // WebSocket connection
  const { status: connectionStatus, lastMessage } = useWebSocket(WS_URL);

  /**
   * Fetch all projects from the API
   */
  const fetchProjects = useCallback(async () => {
    setIsLoading(true);
    setError(null);

    try {
      const response = await fetch(`${API_BASE_URL}/api/projects`);
      const data: ApiResponse<ProjectStatus[]> = await response.json();

      if (data.success && data.data) {
        setProjects(data.data);
      } else {
        setError(data.error || 'Failed to fetch projects');
      }
    } catch (err) {
      console.error('Failed to fetch projects:', err);
      setError('Failed to connect to server');
    } finally {
      setIsLoading(false);
    }
  }, []);

  // Fetch projects on mount
  useEffect(() => {
    fetchProjects();
  }, [fetchProjects]);

  // Handle WebSocket messages
  useEffect(() => {
    if (!lastMessage) return;

    switch (lastMessage.type) {
      case 'project_updated': {
        // Update the project in our list
        setProjects((prev) =>
          prev.map((p) =>
            p.project.id === lastMessage.project.project.id
              ? lastMessage.project
              : p
          )
        );
        break;
      }

      case 'project_registered': {
        // A new project was registered - fetch full status
        // (The message only contains ProjectInfo, not full ProjectStatus)
        fetchProjects();
        break;
      }

      case 'project_unregistered': {
        // Remove the project from our list
        setProjects((prev) =>
          prev.filter((p) => p.project.id !== lastMessage.project_id)
        );
        // Clear selection if the selected project was removed
        if (selectedProjectId === lastMessage.project_id) {
          setSelectedProjectId(null);
        }
        break;
      }

      case 'initial_state': {
        // Server sent initial state (if implemented)
        setProjects(lastMessage.projects);
        break;
      }

      case 'error': {
        console.error('WebSocket error:', lastMessage.message);
        setError(lastMessage.message);
        break;
      }
    }
  }, [lastMessage, selectedProjectId, fetchProjects]);

  /**
   * Select a project by ID
   */
  const selectProject = useCallback((id: string | null) => {
    setSelectedProjectId(id);
  }, []);

  /**
   * Get the currently selected project
   */
  const selectedProject = useMemo(() => {
    if (!selectedProjectId) return null;
    return projects.find((p) => p.project.id === selectedProjectId) || null;
  }, [projects, selectedProjectId]);

  return {
    projects,
    selectedProject,
    selectedProjectId,
    selectProject,
    connectionStatus,
    isLoading,
    error,
    refresh: fetchProjects,
  };
}
