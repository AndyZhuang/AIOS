import { useStore } from '../stores/appStore';
import { Bot, Activity, TrendingUp, Clock, Play, Pause, AlertCircle } from 'lucide-react';
import { formatDistanceToNow } from 'date-fns';

export function Dashboard() {
  const { agents, activities } = useStore();
  
  const runningAgents = agents.filter(a => a.status === 'running').length;
  const totalTasks = activities.filter(a => a.type === 'task_completed').length;
  
  const stats = [
    { label: 'Active Agents', value: runningAgents, icon: Bot, color: 'var(--accent-primary)' },
    { label: 'Tasks Completed', value: totalTasks, icon: Activity, color: 'var(--accent-success)' },
    { label: 'Total Agents', value: agents.length, icon: TrendingUp, color: 'var(--accent-secondary)' },
    { label: 'Pending', value: activities.filter(a => a.type === 'alert').length, icon: AlertCircle, color: 'var(--accent-warning)' },
  ];
  
  const getActivityIcon = (type: string, ariaLabel: string) => {
    switch (type) {
      case 'task_completed': return <Activity size={14} aria-label={ariaLabel} />;
      case 'agent_started': return <Play size={14} aria-label={ariaLabel} />;
      case 'agent_stopped': return <Pause size={14} aria-label={ariaLabel} />;
      case 'alert': return <AlertCircle size={14} aria-label={ariaLabel} />;
      default: return <Clock size={14} aria-label={ariaLabel} />;
    }
  };
  
  return (
    <div className="dashboard" role="region" aria-label="Dashboard">
      <header className="page-header">
        <h1>Dashboard</h1>
        <p className="subtitle">Overview of your AI Agent Operating System</p>
      </header>
      
      <section className="stats-grid" aria-label="System statistics" role="list">
        {stats.map((stat, i) => (
          <div key={i} className="stat-card" role="listitem">
            <div className="stat-icon" style={{ background: stat.color }} aria-hidden="true">
              <stat.icon size={20} color="white" />
            </div>
            <div className="stat-content">
              <span className="stat-value" aria-label={`${stat.label}: ${stat.value}`}>{stat.value}</span>
              <span className="stat-label">{stat.label}</span>
            </div>
          </div>
        ))}
      </section>
      
      <div className="dashboard-grid">
        <section className="agents-overview" aria-labelledby="agents-heading">
          <h2 id="agents-heading">Agents Overview</h2>
          <div className="agents-list">
            {agents.map((agent) => (
              <div key={agent.id} className="agent-row" role="listitem" aria-label={`${agent.name}: ${agent.status}`}>
                <span className="agent-icon">{agent.icon}</span>
                <span className="agent-name">{agent.name}</span>
                <span className={`status-badge ${agent.status}`}>{agent.status}</span>
              </div>
            ))}
          </div>
        </section>
        
        <section className="activity-feed" aria-labelledby="activity-heading">
          <h2 id="activity-heading">Recent Activity</h2>
          <div className="activity-list" role="log" aria-label="Recent system activity" aria-live="polite">
            {activities.length === 0 ? (
              <p className="empty-state">No recent activity</p>
            ) : (
              activities.slice(0, 10).map((activity) => (
                <div key={activity.id} className="activity-item">
                  <span className="activity-icon" aria-hidden="true">
                    {getActivityIcon(activity.type, activity.type)}
                  </span>
                  <div className="activity-content">
                    <p className="activity-message">{activity.message}</p>
                    <span className="activity-time">
                      {formatDistanceToNow(new Date(activity.timestamp), { addSuffix: true })}
                    </span>
                  </div>
                </div>
              ))
            )}
          </div>
        </section>
      </div>
      
      <style>{`
        .dashboard {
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
        
        .stats-grid {
          display: grid;
          grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
          gap: 16px;
          margin-bottom: 24px;
        }
        
        .stat-card {
          display: flex;
          align-items: center;
          gap: 16px;
          padding: 20px;
          background: var(--bg-secondary);
          border: 1px solid var(--border-color);
          border-radius: var(--border-radius);
        }
        
        .stat-icon {
          width: 48px;
          height: 48px;
          border-radius: 12px;
          display: flex;
          align-items: center;
          justify-content: center;
        }
        
        .stat-content {
          display: flex;
          flex-direction: column;
          gap: 4px;
        }
        
        .stat-value {
          font-size: 28px;
          font-weight: 700;
        }
        
        .stat-label {
          font-size: 13px;
          color: var(--text-muted);
        }
        
        .dashboard-grid {
          display: grid;
          grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
          gap: 24px;
        }
        
        .agents-overview,
        .activity-feed {
          background: var(--bg-secondary);
          border: 1px solid var(--border-color);
          border-radius: var(--border-radius);
          padding: 20px;
        }
        
        .agents-overview h2,
        .activity-feed h2 {
          font-size: 16px;
          font-weight: 600;
          margin-bottom: 16px;
        }
        
        .agents-list {
          display: flex;
          flex-direction: column;
          gap: 8px;
        }
        
        .agent-row {
          display: flex;
          align-items: center;
          gap: 12px;
          padding: 12px;
          background: var(--bg-tertiary);
          border-radius: 8px;
        }
        
        .agent-icon {
          font-size: 20px;
        }
        
        .agent-name {
          flex: 1;
          font-weight: 500;
        }
        
        .status-badge {
          padding: 4px 10px;
          border-radius: 12px;
          font-size: 11px;
          text-transform: uppercase;
          font-weight: 600;
        }
        
        .status-badge.running {
          background: var(--accent-success);
          color: white;
        }
        
        .status-badge.idle {
          background: var(--bg-elevated);
          color: var(--text-muted);
        }
        
        .status-badge.paused {
          background: var(--accent-warning);
          color: white;
        }
        
        .status-badge.error {
          background: var(--accent-error);
          color: white;
        }
        
        .activity-list {
          display: flex;
          flex-direction: column;
          gap: 12px;
          max-height: 400px;
          overflow-y: auto;
        }
        
        .activity-item {
          display: flex;
          gap: 12px;
          padding: 12px;
          background: var(--bg-tertiary);
          border-radius: 8px;
        }
        
        .activity-icon {
          width: 28px;
          height: 28px;
          display: flex;
          align-items: center;
          justify-content: center;
          background: var(--bg-elevated);
          border-radius: 6px;
          color: var(--text-muted);
        }
        
        .activity-content {
          flex: 1;
        }
        
        .activity-message {
          font-size: 13px;
          margin-bottom: 4px;
        }
        
        .activity-time {
          font-size: 11px;
          color: var(--text-muted);
        }
        
        .empty-state {
          text-align: center;
          color: var(--text-muted);
          padding: 40px;
        }
      `}</style>
    </div>
  );
}
