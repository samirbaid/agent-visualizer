/**
 * Custom hook for WebSocket connection to the backend
 *
 * This hook manages:
 * - Connection lifecycle (connect, disconnect, reconnect)
 * - Message parsing and handling
 * - Connection status tracking
 *
 * ## Usage:
 * ```tsx
 * const { status, lastMessage } = useWebSocket('ws://localhost:3001/ws/live');
 * ```
 */

import { useEffect, useRef, useState, useCallback } from 'react';
import type { ConnectionStatus, WsMessage } from '../types';

interface UseWebSocketOptions {
  /** Automatically reconnect on disconnect */
  reconnect?: boolean;
  /** Delay between reconnection attempts (ms) */
  reconnectDelay?: number;
  /** Maximum reconnection attempts */
  maxReconnectAttempts?: number;
}

interface UseWebSocketReturn {
  /** Current connection status */
  status: ConnectionStatus;
  /** Last received message */
  lastMessage: WsMessage | null;
  /** Manually reconnect */
  reconnect: () => void;
  /** Manually disconnect */
  disconnect: () => void;
}

export function useWebSocket(
  url: string,
  options: UseWebSocketOptions = {}
): UseWebSocketReturn {
  const {
    reconnect: shouldReconnect = true,
    reconnectDelay = 3000,
    maxReconnectAttempts = 5,
  } = options;

  // State
  const [status, setStatus] = useState<ConnectionStatus>('connecting');
  const [lastMessage, setLastMessage] = useState<WsMessage | null>(null);

  // Refs (persist across renders without triggering re-renders)
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectAttemptsRef = useRef(0);
  const reconnectTimeoutRef = useRef<number | null>(null);

  /**
   * Connect to the WebSocket server
   */
  const connect = useCallback(() => {
    // Clean up existing connection
    if (wsRef.current) {
      wsRef.current.close();
    }

    setStatus('connecting');

    try {
      const ws = new WebSocket(url);
      wsRef.current = ws;

      ws.onopen = () => {
        console.log('[WebSocket] Connected');
        setStatus('connected');
        reconnectAttemptsRef.current = 0; // Reset reconnect counter
      };

      ws.onmessage = (event) => {
        try {
          const message = JSON.parse(event.data) as WsMessage;
          console.log('[WebSocket] Received:', message.type);
          setLastMessage(message);
        } catch (err) {
          console.error('[WebSocket] Failed to parse message:', err);
        }
      };

      ws.onclose = (event) => {
        console.log('[WebSocket] Disconnected', event.code, event.reason);
        setStatus('disconnected');
        wsRef.current = null;

        // Attempt reconnect if enabled and not at max attempts
        if (
          shouldReconnect &&
          reconnectAttemptsRef.current < maxReconnectAttempts
        ) {
          reconnectAttemptsRef.current += 1;
          console.log(
            `[WebSocket] Reconnecting in ${reconnectDelay}ms (attempt ${reconnectAttemptsRef.current}/${maxReconnectAttempts})`
          );
          reconnectTimeoutRef.current = window.setTimeout(connect, reconnectDelay);
        }
      };

      ws.onerror = (error) => {
        console.error('[WebSocket] Error:', error);
        setStatus('error');
      };
    } catch (err) {
      console.error('[WebSocket] Failed to create connection:', err);
      setStatus('error');
    }
  }, [url, shouldReconnect, reconnectDelay, maxReconnectAttempts]);

  /**
   * Disconnect from the WebSocket server
   */
  const disconnect = useCallback(() => {
    // Clear any pending reconnect
    if (reconnectTimeoutRef.current) {
      clearTimeout(reconnectTimeoutRef.current);
      reconnectTimeoutRef.current = null;
    }

    // Close the connection
    if (wsRef.current) {
      wsRef.current.close();
      wsRef.current = null;
    }

    setStatus('disconnected');
  }, []);

  /**
   * Manually trigger a reconnect
   */
  const manualReconnect = useCallback(() => {
    reconnectAttemptsRef.current = 0; // Reset counter
    connect();
  }, [connect]);

  // Connect on mount, disconnect on unmount
  useEffect(() => {
    connect();

    // Cleanup function runs on unmount
    return () => {
      if (reconnectTimeoutRef.current) {
        clearTimeout(reconnectTimeoutRef.current);
      }
      if (wsRef.current) {
        wsRef.current.close();
      }
    };
  }, [connect]);

  return {
    status,
    lastMessage,
    reconnect: manualReconnect,
    disconnect,
  };
}
