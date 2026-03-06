import { useStore } from '../stores/appStore';
import { Key, Globe, Bell, Keyboard, Monitor, Save, Eye, EyeOff } from 'lucide-react';
import { useState } from 'react';
import { useInputValidation, apiKeyRules } from '../hooks/useInputValidation';

const llmProviders = [
  { id: 'openai', name: 'OpenAI', models: ['gpt-4o', 'gpt-4o-mini', 'o1', 'o3-mini'] },
  { id: 'anthropic', name: 'Anthropic', models: ['claude-3-5-sonnet', 'claude-3-7-sonnet', 'claude-opus'] },
  { id: 'google', name: 'Google Gemini', models: ['gemini-2.0-flash', 'gemini-pro'] },
  { id: 'ollama', name: 'Ollama (Local)', models: ['llama3', 'mistral', 'codellama'] },
  { id: 'deepseek', name: 'DeepSeek', models: ['deepseek-chat', 'deepseek-coder'] },
];

export function Settings() {
  const { llmProvider, llmModel, apiKey, setLlmProvider, setLlmModel, setApiKey } = useStore();
  const [showApiKey, setShowApiKey] = useState(false);
  const [saved, setSaved] = useState(false);
  const [validationAttempted, setValidationAttempted] = useState(false);

  const apiKeyValidation = useInputValidation(apiKeyRules);

  const currentProvider = llmProviders.find(p => p.id === llmProvider);
  
  const handleSave = () => {
    setValidationAttempted(true);
    const isValid = apiKeyValidation.validateAndSet(apiKey);

    if (!isValid) {
      return;
    }

    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };
  
  return (
    <div className="settings-page">
      <header className="page-header">
        <h1>Settings</h1>
        <p className="subtitle">Configure your AI Agent Operating System</p>
      </header>
      
      <div className="settings-sections">
        <section className="settings-section" aria-labelledby="llm-heading">
          <div className="section-header">
            <Key size={18} />
            <h2 id="llm-heading">LLM Provider</h2>
          </div>
          
          <div className="settings-group">
            <label htmlFor="provider-select">Provider</label>
            <select
              id="provider-select"
              value={llmProvider}
              onChange={(e) => setLlmProvider(e.target.value)}
            >
              {llmProviders.map((provider) => (
                <option key={provider.id} value={provider.id}>
                  {provider.name}
                </option>
              ))}
            </select>
          </div>
          
          <div className="settings-group">
            <label htmlFor="model-select">Model</label>
            <select
              id="model-select"
              value={llmModel}
              onChange={(e) => setLlmModel(e.target.value)}
            >
              {currentProvider?.models.map((model) => (
                <option key={model} value={model}>
                  {model}
                </option>
              ))}
            </select>
          </div>
          
          <div className="settings-group">
            <label htmlFor="api-key-input">API Key</label>
            <div className="api-key-input">
              <input
                id="api-key-input"
                type={showApiKey ? 'text' : 'password'}
                value={apiKey}
                onChange={(e) => {
                  setApiKey(e.target.value);
                  if (validationAttempted) {
                    apiKeyValidation.validateAndSet(e.target.value);
                  }
                }}
                onBlur={apiKeyValidation.handleBlur}
                placeholder="Enter your API key..."
                className={apiKeyValidation.error ? 'input-error' : ''}
                aria-invalid={!!apiKeyValidation.error}
                aria-describedby={apiKeyValidation.error ? 'api-key-error' : undefined}
              />
              <button
                className="toggle-visibility"
                onClick={() => setShowApiKey(!showApiKey)}
                aria-label={showApiKey ? 'Hide API key' : 'Show API key'}
              >
                {showApiKey ? <EyeOff size={16} /> : <Eye size={16} />}
              </button>
            </div>
            {apiKeyValidation.error && (
              <span className="error-message" id="api-key-error">{apiKeyValidation.error}</span>
            )}
            <span className="hint">
              Your API key is stored locally and never sent to external servers
            </span>
          </div>
        </section>
        
        <section className="settings-section" aria-labelledby="channels-heading">
          <div className="section-header">
            <Globe size={18} />
            <h2 id="channels-heading">Channels</h2>
          </div>
          
          <div className="channels-grid">
            {['Telegram', 'Discord', 'Slack', 'WhatsApp', 'Email', 'Webhook'].map((channel) => (
              <div key={channel} className="channel-item">
                <span className="channel-name">{channel}</span>
                <label className="toggle">
                  <input type="checkbox" aria-label={`Enable ${channel}`} />
                  <span className="toggle-slider"></span>
                </label>
              </div>
            ))}
          </div>
        </section>
        
        <section className="settings-section" aria-labelledby="notifications-heading">
          <div className="section-header">
            <Bell size={18} />
            <h2 id="notifications-heading">Notifications</h2>
          </div>
          
          <div className="settings-group">
            <label htmlFor="desktop-notifications">Desktop Notifications</label>
            <label className="toggle">
              <input type="checkbox" id="desktop-notifications" defaultChecked />
              <span className="toggle-slider"></span>
            </label>
          </div>
          
          <div className="settings-group">
            <label htmlFor="task-completion">Agent Task Completion</label>
            <label className="toggle">
              <input type="checkbox" id="task-completion" defaultChecked />
              <span className="toggle-slider"></span>
            </label>
          </div>
          
          <div className="settings-group">
            <label htmlFor="alerts">Alerts & Warnings</label>
            <label className="toggle">
              <input type="checkbox" id="alerts" defaultChecked />
              <span className="toggle-slider"></span>
            </label>
          </div>
        </section>
        
        <section className="settings-section" aria-labelledby="window-heading">
          <div className="section-header">
            <Monitor size={18} />
            <h2 id="window-heading">Window Behavior</h2>
          </div>
          
          <div className="settings-group">
            <label htmlFor="start-minimized">Start minimized to tray</label>
            <label className="toggle">
              <input type="checkbox" id="start-minimized" />
              <span className="toggle-slider"></span>
            </label>
          </div>
          
          <div className="settings-group">
            <label htmlFor="start-boot">Start on system boot</label>
            <label className="toggle">
              <input type="checkbox" id="start-boot" />
              <span className="toggle-slider"></span>
            </label>
          </div>
          
          <div className="settings-group">
            <label htmlFor="always-top">Always on top</label>
            <label className="toggle">
              <input type="checkbox" id="always-top" />
              <span className="toggle-slider"></span>
            </label>
          </div>
        </section>
        
        <section className="settings-section" aria-labelledby="shortcuts-heading">
          <div className="section-header">
            <Keyboard size={18} />
            <h2 id="shortcuts-heading">Global Shortcuts</h2>
          </div>
          
          <div className="shortcuts-list">
            <div className="shortcut-item">
              <span>Quick Command</span>
              <kbd aria-label="Control Shift A">Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>A</kbd>
            </div>
            <div className="shortcut-item">
              <span>Clipboard Agent</span>
              <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd>
            </div>
            <div className="shortcut-item">
              <span>Show Hands Panel</span>
              <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>H</kbd>
            </div>
          </div>
        </section>
      </div>
      
      <div className="settings-footer">
        <button className={`save-btn ${saved ? 'saved' : ''}`} onClick={handleSave}>
          <Save size={16} />
          {saved ? 'Saved!' : 'Save Settings'}
        </button>
      </div>
      
      <style>{`
        .settings-page {
          padding: 24px;
          max-width: 800px;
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
        
        .settings-sections {
          display: flex;
          flex-direction: column;
          gap: 20px;
        }
        
        .settings-section {
          background: var(--bg-secondary);
          border: 1px solid var(--border-color);
          border-radius: var(--border-radius);
          padding: 20px;
        }
        
        .section-header {
          display: flex;
          align-items: center;
          gap: 10px;
          margin-bottom: 20px;
          padding-bottom: 12px;
          border-bottom: 1px solid var(--border-color);
          color: var(--text-primary);
        }
        
        .section-header h2 {
          font-size: 15px;
          font-weight: 600;
        }
        
        .settings-group {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 12px 0;
          border-bottom: 1px solid var(--border-color);
        }
        
        .settings-group:last-child {
          border-bottom: none;
        }
        
        .settings-group label:first-child {
          font-size: 13px;
          color: var(--text-secondary);
        }
        
        .settings-group select,
        .settings-group input[type="text"],
        .settings-group input[type="password"] {
          padding: 8px 12px;
          background: var(--bg-tertiary);
          border: 1px solid var(--border-color);
          border-radius: 6px;
          color: var(--text-primary);
          min-width: 200px;
        }
        
        .api-key-input {
          display: flex;
          gap: 8px;
          flex: 1;
          max-width: 300px;
        }
        
        .api-key-input input {
          flex: 1;
          min-width: 0;
        }
        
        .toggle-visibility {
          background: var(--bg-tertiary);
          border: 1px solid var(--border-color);
          border-radius: 6px;
          padding: 8px;
          color: var(--text-secondary);
          cursor: pointer;
        }
        
        .toggle-visibility:hover,
        .toggle-visibility:focus {
          color: var(--text-primary);
          outline: 2px solid var(--accent-primary);
          outline-offset: 2px;
        }
        
        .hint {
          display: block;
          font-size: 11px;
          color: var(--text-muted);
          margin-top: 8px;
          text-align: right;
        }
        
        .input-error {
          border-color: var(--accent-error) !important;
        }
        
        .error-message {
          display: block;
          font-size: 11px;
          color: var(--accent-error);
          margin-top: 6px;
          text-align: right;
        }
        
        .toggle {
          position: relative;
          display: inline-block;
          width: 44px;
          height: 24px;
        }
        
        .toggle input {
          opacity: 0;
          width: 0;
          height: 0;
        }
        
        .toggle-slider {
          position: absolute;
          cursor: pointer;
          top: 0;
          left: 0;
          right: 0;
          bottom: 0;
          background: var(--bg-tertiary);
          border-radius: 24px;
          transition: 0.2s;
        }
        
        .toggle-slider:before {
          position: absolute;
          content: "";
          height: 18px;
          width: 18px;
          left: 3px;
          bottom: 3px;
          background: white;
          border-radius: 50%;
          transition: 0.2s;
        }
        
        .toggle input:checked + .toggle-slider {
          background: var(--accent-primary);
        }
        
        .toggle input:checked + .toggle-slider:before {
          transform: translateX(20px);
        }
        
        .channels-grid {
          display: grid;
          grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
          gap: 12px;
        }
        
        .channel-item {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 12px;
          background: var(--bg-tertiary);
          border-radius: 8px;
        }
        
        .channel-name {
          font-size: 13px;
        }
        
        .shortcuts-list {
          display: flex;
          flex-direction: column;
          gap: 8px;
        }
        
        .shortcut-item {
          display: flex;
          align-items: center;
          justify-content: space-between;
          padding: 12px;
          background: var(--bg-tertiary);
          border-radius: 8px;
          font-size: 13px;
        }
        
        kbd {
          padding: 4px 8px;
          background: var(--bg-elevated);
          border-radius: 4px;
          font-size: 11px;
          font-family: monospace;
        }
        
        .settings-footer {
          margin-top: 24px;
          display: flex;
          justify-content: flex-end;
        }
        
        .save-btn {
          display: flex;
          align-items: center;
          gap: 8px;
          padding: 12px 24px;
          background: var(--accent-primary);
          border: none;
          border-radius: 8px;
          color: white;
          font-size: 14px;
          font-weight: 500;
          transition: all 0.15s ease;
          cursor: pointer;
        }
        
        .save-btn:hover {
          background: var(--accent-secondary);
        }
        
        .save-btn.saved {
          background: var(--accent-success);
        }
        
        .save-btn:focus-visible {
          outline: 2px solid var(--accent-primary);
          outline-offset: 2px;
        }
      `}</style>
    </div>
  );
}
