import { useStore, Agent } from '../stores/appStore';
import { Play, Pause, Settings, Clock } from 'lucide-react';

export function Agents() {
  const { agents, updateAgentStatus, addActivity } = useStore();
  
  const handleToggleAgent = (agent: Agent) => {
    const newStatus = agent.status === 'running' ? 'idle' : 'running';
    updateAgentStatus(agent.id, newStatus);
    
    addActivity({
      id: Date.now().toString(),
      type: newStatus === 'running' ? 'agent_started' : 'agent_stopped',
      message: `${agent.name} agent ${newStatus === 'running' ? 'started' : 'stopped'}`,
      timestamp: new Date().toISOString(),
      agentId: agent.id,
    });
  };
  
  return (
    <div className="agents-page" role="region" aria-label="Agents management">
      <header className="page-header">
        <h1>Agents</h1>
        <p className="subtitle">Manage your autonomous AI agents (Hands)</p>
      </header>
      
      <div className="agents-grid" role="list" aria-label="Available agents">
        {agents.map((agent) => (
          <div
            key={agent.id}
            className={`agent-panel ${agent.status}`}
            role="listitem"
            aria-label={`${agent.name} agent, ${agent.status} status`}
          >
            <div className="agent-header">
              <span className="agent-emoji" aria-hidden="true">{agent.icon}</span>
              <div className="agent-title">
                <h3>{agent.name}</h3>
                <span
                  className={`status-indicator ${agent.status}`}
                  aria-label={`Status: ${agent.status}`}
                >
                  {agent.status === 'running' && <span className="pulse" aria-hidden="true"></span>}
                  <span aria-hidden="true">{agent.status}</span>
                </span>
              </div>
            </div>
            
            <p className="agent-description">{agent.description}</p>
            
            <div className="agent-meta">
              <div className="meta-item">
                <Clock size={14} />
                <span>Type: {agent.type}</span>
              </div>
              {agent.lastRun && (
                <div className="meta-item">
                  <span>Last run: {new Date(agent.lastRun).toLocaleString()}</span>
                </div>
              )}
            </div>
            
            <div className="agent-actions" role="group" aria-label={`${agent.name} agent actions`}>
              <button
                className={`action-btn ${agent.status === 'running' ? 'stop' : 'start'}`}
                onClick={() => handleToggleAgent(agent)}
                aria-label={`${agent.status === 'running' ? 'Stop' : 'Start'} ${agent.name} agent`}
                aria-pressed={agent.status === 'running'}
              >
                {agent.status === 'running' ? (
                  <>
                    <Pause size={16} aria-hidden="true" />
                    Stop
                  </>
                ) : (
                  <>
                    <Play size={16} aria-hidden="true" />
                    Start
                  </>
                )}
              </button>
              <button
                className="action-btn secondary"
                aria-label={`Configure ${agent.name} agent`}
              >
                <Settings size={16} aria-hidden="true" />
                Configure
              </button>
            </div>
            
            {agent.status === 'running' && (
              <div className="agent-status-bar">
                <div className="progress-bar">
                  <div className="progress-fill"></div>
                </div>
                <span className="status-text">Processing tasks...</span>
              </div>
            )}
          </div>
        ))}
      </div>
      
      <style>{`
        .agents-page {
          padding: 24px;
          max-width: 1400px;
          margin: 0 auto;
        }
        
        .page-header {
          margin-bottom: 24px;
        }
        
        .page-header h1 {
          font-size: 24px;
          font-weight: 600;
          margin-bottom: 4px;
        }
        
        .subtitle {
          color: var(--text-secondary);
        }
        
        .agents-grid {
          display: grid;
          grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
          gap: 20px;
        }
        
        .agent-panel {
          background: var(--bg-secondary);
          border: 1px solid var(--border-color);
          border-radius: var(--border-radius);
          padding: 20px;
          display: flex;
          flex-direction: column;
          gap: 16px;
          transition: all 0.2s ease;
        }
        
        .agent-panel:hover {
          border-color: var(--accent-primary);
          box-shadow: var(--shadow-md);
        }
        
        .agent-panel.running {
          border-color: var(--accent-success);
        }
        
        .agent-header {
          display: flex;
          align-items: center;
          gap: 12px;
        }
        
        .agent-emoji {
          font-size: 32px;
        }
        
        .agent-title {
          display: flex;
          flex-direction: column;
          gap: 4px;
        }
        
        .agent-title h3 {
          font-size: 18px;
          font-weight: 600;
        }
        
        .status-indicator {
          display: flex;
          align-items: center;
          gap: 6px;
          font-size: 12px;
          text-transform: capitalize;
          color: var(--text-muted);
        }
        
        .status-indicator.running {
          color: var(--accent-success);
        }
        
        .status-indicator.error {
          color: var(--accent-error);
        }
        
        .pulse {
          width: 8px;
          height: 8px;
          background: var(--accent-success);
          border-radius: 50%;
          animation: pulse 1.5s ease-in-out infinite;
        }
        
        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.5; }
        }
        
        .agent-description {
          font-size: 14px;
          color: var(--text-secondary);
          line-height: 1.5;
        }
        
        .agent-meta {
          display: flex;
          flex-wrap: wrap;
          gap: 16px;
          font-size: 12px;
          color: var(--text-muted);
        }
        
        .meta-item {
          display: flex;
          align-items: center;
          gap: 6px;
        }
        
        .agent-actions {
          display: flex;
          gap: 8px;
          margin-top: auto;
        }
        
        .action-btn {
          display: flex;
          align-items: center;
          gap: 6px;
          padding: 8px 16px;
          border: none;
          border-radius: 6px;
          font-size: 13px;
          font-weight: 500;
          cursor: pointer;
          transition: all 0.15s ease;
        }
        
        .action-btn.start {
          background: var(--accent-success);
          color: white;
        }
        
        .action-btn.stop {
          background: var(--accent-error);
          color: white;
        }
        
        .action-btn.secondary {
          background: var(--bg-tertiary);
          color: var(--text-secondary);
        }
        
        .action-btn:hover {
          opacity: 0.9;
          transform: translateY(-1px);
        }
        
        .action-btn:focus-visible {
          outline: 2px solid var(--accent-primary);
          outline-offset: 2px;
        }
        
        .agent-status-bar {
          display: flex;
          flex-direction: column;
          gap: 8px;
          padding-top: 12px;
          border-top: 1px solid var(--border-color);
        }
        
        .progress-bar {
          height: 4px;
          background: var(--bg-tertiary);
          border-radius: 2px;
          overflow: hidden;
        }
        
        .progress-fill {
          height: 100%;
          width: 60%;
          background: var(--accent-success);
          border-radius: 2px;
          animation: progress 2s ease-in-out infinite;
        }
        
        @keyframes progress {
          0% { width: 0%; }
          50% { width: 80%; }
          100% { width: 100%; }
        }
        
        .status-text {
          font-size: 11px;
          color: var(--text-muted);
        }
      `}</style>
    </div>
  );
}
