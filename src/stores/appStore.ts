import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';

export interface Agent {
  id: string;
  name: string;
  description: string;
  type: 'researcher' | 'collector' | 'lead' | 'clip' | 'browser' | 'predictor' | 'twitter' | 'custom';
  status: 'idle' | 'running' | 'paused' | 'error';
  lastRun?: string;
  nextRun?: string;
  icon: string;
}

export interface Message {
  id: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp: string;
}

export interface Activity {
  id: string;
  type: 'task_completed' | 'agent_started' | 'agent_stopped' | 'alert' | 'info';
  message: string;
  timestamp: string;
  agentId?: string;
}

interface AppState {
  agents: Agent[];
  messages: Record<string, Message[]>;
  activities: Activity[];
  llmProvider: string;
  llmModel: string;
  apiKey: string;
  isConnected: boolean;
  addMessage: (agentId: string, message: Message) => void;
  setMessages: (agentId: string, messages: Message[]) => void;
  addActivity: (activity: Activity) => void;
  updateAgentStatus: (agentId: string, status: Agent['status']) => void;
  setLlmProvider: (provider: string) => void;
  setLlmModel: (model: string) => void;
  setApiKey: (key: string) => void;
  setConnected: (connected: boolean) => void;
}

const defaultAgents: Agent[] = [
  {
    id: 'researcher',
    name: 'Researcher',
    description: 'Deep autonomous research with source citation',
    type: 'researcher',
    status: 'idle',
    icon: '🔍',
  },
  {
    id: 'collector',
    name: 'Collector',
    description: 'OSINT monitoring and change detection',
    type: 'collector',
    status: 'idle',
    icon: '📡',
  },
  {
    id: 'lead',
    name: 'Lead',
    description: 'Prospect discovery and scoring',
    type: 'lead',
    status: 'idle',
    icon: '🎯',
  },
  {
    id: 'clip',
    name: 'Clip',
    description: 'Video content processing',
    type: 'clip',
    status: 'idle',
    icon: '✂️',
  },
  {
    id: 'browser',
    name: 'Browser',
    description: 'Web automation with approval gates',
    type: 'browser',
    status: 'idle',
    icon: '🌐',
  },
  {
    id: 'predictor',
    name: 'Predictor',
    description: 'Forecasting with confidence intervals',
    type: 'predictor',
    status: 'idle',
    icon: '📊',
  },
  {
    id: 'twitter',
    name: 'Twitter',
    description: 'Social media management',
    type: 'twitter',
    status: 'idle',
    icon: '🐦',
  },
];

const storage = {
  getItem: (name: string): string | null => {
    try {
      return localStorage.getItem(name);
    } catch {
      return null;
    }
  },
  setItem: (name: string, value: string): void => {
    try {
      localStorage.setItem(name, value);
    } catch {
      console.warn('Failed to save to localStorage');
    }
  },
  removeItem: (name: string): void => {
    try {
      localStorage.removeItem(name);
    } catch {
      console.warn('Failed to remove from localStorage');
    }
  },
};

export const useStore = create<AppState>()(
  persist(
    (set) => ({
      agents: defaultAgents,
      messages: {},
      activities: [],
      llmProvider: 'openai',
      llmModel: 'gpt-4o',
      apiKey: '',
      isConnected: false,

      addMessage: (agentId, message) =>
        set((state) => ({
          messages: {
            ...state.messages,
            [agentId]: [...(state.messages[agentId] || []), message],
          },
        })),

      setMessages: (agentId, messages) =>
        set((state) => ({
          messages: { ...state.messages, [agentId]: messages },
        })),

      addActivity: (activity) =>
        set((state) => ({
          activities: [activity, ...state.activities].slice(0, 100),
        })),

      updateAgentStatus: (agentId, status) =>
        set((state) => ({
          agents: state.agents.map((agent) =>
            agent.id === agentId ? { ...agent, status, lastRun: status === 'running' ? new Date().toISOString() : agent.lastRun } : agent
          ),
        })),

      setLlmProvider: (provider) => set({ llmProvider: provider }),
      setLlmModel: (model) => set({ llmModel: model }),
      setApiKey: (key) => set({ apiKey: key }),
      setConnected: (connected) => set({ isConnected: connected }),
    }),
    {
      name: 'agent-os-storage',
      storage: createJSONStorage(() => storage),
      partialize: (state) => ({
        llmProvider: state.llmProvider,
        llmModel: state.llmModel,
        apiKey: state.apiKey,
        messages: state.messages,
        activities: state.activities,
        agents: state.agents,
      }),
    }
  )
);
