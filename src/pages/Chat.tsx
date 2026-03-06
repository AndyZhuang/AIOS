import { useState, useRef, useEffect } from 'react';
import { useParams } from 'react-router-dom';
import { useStore, Message } from '../stores/appStore';
import { Send, Bot, User, Loader2, AlertCircle } from 'lucide-react';
import { useInputValidation, messageRules } from '../hooks/useInputValidation';

export function Chat() {
  const { agentId } = useParams();
  const { agents, messages, addMessage } = useStore();
  const [input, setInput] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const messageValidation = useInputValidation(messageRules);
  
  const currentAgent = agents.find(a => a.id === agentId) || agents[0];
  const currentMessages = messages[currentAgent?.id] || [];
  
  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [currentMessages]);
  
  const handleSend = async () => {
    const isValid = messageValidation.validateAndSet(input);
    if (!isValid || !currentAgent) return;
    
    const userMessage: Message = {
      id: Date.now().toString(),
      role: 'user',
      content: input.trim(),
      timestamp: new Date().toISOString(),
    };
    
    addMessage(currentAgent.id, userMessage);
    setInput('');
    setIsLoading(true);
    
    setTimeout(() => {
      const assistantMessage: Message = {
        id: (Date.now() + 1).toString(),
        role: 'assistant',
        content: `I received your message: "${userMessage.content}". This is a demo response. In the full version, I would process this using the ${currentAgent.name} agent capabilities.`,
        timestamp: new Date().toISOString(),
      };
      addMessage(currentAgent.id, assistantMessage);
      setIsLoading(false);
    }, 1000);
  };
  
  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };
  
  return (
    <div className="chat-page" role="application" aria-label="Chat with agents">
      <aside className="chat-sidebar" role="navigation" aria-label="Agent selection">
        <h3>Agents</h3>
        <div className="agent-list" role="listbox" aria-label="Select an agent">
          {agents.map((agent) => (
            <a
              key={agent.id}
              href={`/chat/${agent.id}`}
              className={`agent-item ${currentAgent?.id === agent.id ? 'active' : ''}`}
              role="option"
              aria-selected={currentAgent?.id === agent.id}
            >
              <span className="agent-icon" aria-hidden="true">{agent.icon}</span>
              <span className="agent-name">{agent.name}</span>
              <span className={`status-dot ${agent.status}`} aria-hidden="true"></span>
            </a>
          ))}
        </div>
      </aside>
      
      <div className="chat-main" role="main" aria-label="Chat conversation">
        <header className="chat-header">
          <div className="chat-agent-info">
            <span className="agent-avatar" aria-hidden="true">{currentAgent?.icon}</span>
            <div className="agent-details">
              <h2>{currentAgent?.name}</h2>
              <span className="agent-status" aria-live="polite">{currentAgent?.status}</span>
            </div>
          </div>
        </header>
        
        <div className="messages-container" role="log" aria-label="Message history" aria-live="polite">
          {currentMessages.length === 0 ? (
            <div className="welcome-message">
              <Bot size={48} aria-hidden="true" />
              <h3>Welcome to {currentAgent?.name}</h3>
              <p>Start a conversation with your AI agent</p>
            </div>
          ) : (
            currentMessages.map((msg) => (
              <div key={msg.id} className={`message ${msg.role}`} role="article" aria-label={`${msg.role} message`}>
                <div className="message-avatar">
                  {msg.role === 'user' ? <User size={16} /> : <Bot size={16} />}
                </div>
                <div className="message-content">
                  <p>{msg.content}</p>
                  <span className="message-time">
                    {new Date(msg.timestamp).toLocaleTimeString()}
                  </span>
                </div>
              </div>
            ))
          )}
          {isLoading && (
            <div className="message assistant loading" role="status" aria-label="Loading response">
              <div className="message-avatar">
                <Bot size={16} />
              </div>
              <div className="message-content">
                <Loader2 className="spinner" size={16} />
              </div>
            </div>
          )}
          <div ref={messagesEndRef} />
        </div>
        
        <div className="chat-input-container">
          <div className="input-wrapper">
            <input
              type="text"
              value={input}
              onChange={(e) => {
                setInput(e.target.value);
                messageValidation.clearError();
              }}
              onBlur={messageValidation.handleBlur}
              onKeyDown={handleKeyDown}
              placeholder={`Message ${currentAgent?.name}...`}
              disabled={isLoading}
              className={messageValidation.error ? 'input-error' : ''}
              aria-invalid={!!messageValidation.error}
              aria-describedby={messageValidation.error ? 'message-error' : undefined}
              aria-label="Message input"
            />
            {messageValidation.error && (
              <span className="input-error-message" id="message-error">
                <AlertCircle size={14} />
                {messageValidation.error}
              </span>
            )}
          </div>
          <button
            onClick={handleSend}
            disabled={!input.trim() || isLoading}
            aria-label="Send message"
          >
            <Send size={18} />
          </button>
        </div>
      </div>
      
      <style>{`
        .chat-page {
          display: flex;
          height: 100%;
        }
        
        .chat-sidebar {
          width: 200px;
          background: var(--bg-secondary);
          border-right: 1px solid var(--border-color);
          padding: 16px;
          display: flex;
          flex-direction: column;
        }
        
        .chat-sidebar h3 {
          font-size: 12px;
          text-transform: uppercase;
          color: var(--text-muted);
          margin-bottom: 12px;
        }
        
        .agent-list {
          display: flex;
          flex-direction: column;
          gap: 4px;
        }
        
        .agent-item {
          display: flex;
          align-items: center;
          gap: 10px;
          padding: 10px 12px;
          border-radius: 8px;
          color: var(--text-secondary);
          transition: all 0.15s ease;
          text-decoration: none;
        }
        
        .agent-item:hover {
          background: var(--bg-tertiary);
          color: var(--text-primary);
        }
        
        .agent-item.active {
          background: var(--accent-primary);
          color: white;
        }
        
        .agent-icon {
          font-size: 18px;
        }
        
        .agent-name {
          flex: 1;
          font-size: 13px;
        }
        
        .status-dot {
          width: 6px;
          height: 6px;
          border-radius: 50%;
          background: var(--text-muted);
        }
        
        .status-dot.running {
          background: var(--accent-success);
        }
        
        .chat-main {
          flex: 1;
          display: flex;
          flex-direction: column;
        }
        
        .chat-header {
          padding: 16px 20px;
          border-bottom: 1px solid var(--border-color);
          background: var(--bg-secondary);
        }
        
        .chat-agent-info {
          display: flex;
          align-items: center;
          gap: 12px;
        }
        
        .agent-avatar {
          font-size: 28px;
        }
        
        .agent-details h2 {
          font-size: 16px;
          font-weight: 600;
        }
        
        .agent-status {
          font-size: 11px;
          color: var(--text-muted);
          text-transform: uppercase;
        }
        
        .messages-container {
          flex: 1;
          overflow-y: auto;
          padding: 20px;
          display: flex;
          flex-direction: column;
          gap: 16px;
        }
        
        .welcome-message {
          flex: 1;
          display: flex;
          flex-direction: column;
          align-items: center;
          justify-content: center;
          color: var(--text-muted);
          text-align: center;
        }
        
        .welcome-message h3 {
          margin: 16px 0 8px;
          color: var(--text-primary);
        }
        
        .welcome-message p {
          font-size: 13px;
        }
        
        .message {
          display: flex;
          gap: 12px;
          max-width: 70%;
        }
        
        .message.user {
          align-self: flex-end;
          flex-direction: row-reverse;
        }
        
        .message-avatar {
          width: 32px;
          height: 32px;
          border-radius: 8px;
          background: var(--bg-tertiary);
          display: flex;
          align-items: center;
          justify-content: center;
          color: var(--text-secondary);
          flex-shrink: 0;
        }
        
        .message.user .message-avatar {
          background: var(--accent-primary);
          color: white;
        }
        
        .message-content {
          background: var(--bg-secondary);
          border: 1px solid var(--border-color);
          border-radius: 12px;
          padding: 12px 16px;
        }
        
        .message.user .message-content {
          background: var(--accent-primary);
          border-color: var(--accent-primary);
          color: white;
        }
        
        .message-content p {
          font-size: 14px;
          line-height: 1.5;
        }
        
        .message-time {
          display: block;
          font-size: 10px;
          color: var(--text-muted);
          margin-top: 6px;
        }
        
        .message.user .message-time {
          color: rgba(255,255,255,0.6);
        }
        
        .message.loading .message-content {
          display: flex;
          align-items: center;
          justify-content: center;
          min-width: 60px;
        }
        
        .spinner {
          animation: spin 1s linear infinite;
        }
        
        @keyframes spin {
          from { transform: rotate(0deg); }
          to { transform: rotate(360deg); }
        }
        
        .chat-input-container {
          padding: 16px 20px;
          border-top: 1px solid var(--border-color);
          background: var(--bg-secondary);
          display: flex;
          gap: 12px;
        }
        
        .chat-input-container input {
          flex: 1;
          padding: 12px 16px;
          background: var(--bg-tertiary);
          border: 1px solid var(--border-color);
          border-radius: 8px;
          color: var(--text-primary);
          outline: none;
        }
        
        .chat-input-container input:focus {
          border-color: var(--accent-primary);
        }
        
        .chat-input-container input.input-error {
          border-color: var(--accent-error);
        }
        
        .chat-input-container .input-wrapper {
          flex: 1;
          position: relative;
        }
        
        .input-error-message {
          position: absolute;
          bottom: -24px;
          left: 0;
          font-size: 11px;
          color: var(--accent-error);
          display: flex;
          align-items: center;
          gap: 4px;
        }
        
        .chat-input-container button {
          padding: 12px 20px;
          background: var(--accent-primary);
          border: none;
          border-radius: 8px;
          color: white;
          display: flex;
          align-items: center;
          justify-content: center;
        }
        
        .chat-input-container button:hover:not(:disabled) {
          background: var(--accent-secondary);
        }
        
        .chat-input-container button:disabled {
          opacity: 0.5;
          cursor: not-allowed;
        }
      `}</style>
    </div>
  );
}
