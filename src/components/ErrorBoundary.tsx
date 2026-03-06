import React, { ErrorInfo, ReactNode } from 'react';

interface Props {
  children: ReactNode;
  fallback?: ReactNode;
}

interface State {
  hasError: boolean;
  error: Error | null;
}

export class ErrorBoundary extends React.Component<Props, State> {
  constructor(props: Props) {
    super(props);
    this.state = { hasError: false, error: null };
  }

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error('ErrorBoundary caught an error:', error, errorInfo);
  }

  handleRetry = () => {
    this.setState({ hasError: false, error: null });
  };

  render() {
    if (this.state.hasError) {
      if (this.props.fallback) {
        return this.props.fallback;
      }

      return (
        <div className="error-boundary">
          <div className="error-content">
            <div className="error-icon">⚠️</div>
            <h2>Something went wrong</h2>
            <p className="error-message">
              {this.state.error?.message || 'An unexpected error occurred'}
            </p>
            <div className="error-actions">
              <button onClick={this.handleRetry} className="retry-btn">
                Try Again
              </button>
              <button onClick={() => window.location.reload()} className="reload-btn">
                Reload Page
              </button>
            </div>
          </div>
          <style>{`
            .error-boundary {
              display: flex;
              align-items: center;
              justify-content: center;
              min-height: 100vh;
              background: var(--bg-primary);
              padding: 20px;
            }
            .error-content {
              text-align: center;
              max-width: 400px;
            }
            .error-icon {
              font-size: 64px;
              margin-bottom: 16px;
            }
            .error-content h2 {
              font-size: 24px;
              margin-bottom: 8px;
              color: var(--text-primary);
            }
            .error-message {
              color: var(--text-secondary);
              margin-bottom: 24px;
              font-size: 14px;
            }
            .error-actions {
              display: flex;
              gap: 12px;
              justify-content: center;
            }
            .retry-btn, .reload-btn {
              padding: 10px 20px;
              border-radius: 8px;
              font-size: 14px;
              cursor: pointer;
              transition: all 0.2s;
            }
            .retry-btn {
              background: var(--accent-primary);
              color: white;
              border: none;
            }
            .retry-btn:hover {
              background: var(--accent-secondary);
            }
            .reload-btn {
              background: transparent;
              color: var(--text-secondary);
              border: 1px solid var(--border-color);
            }
            .reload-btn:hover {
              border-color: var(--text-primary);
              color: var(--text-primary);
            }
          `}</style>
        </div>
      );
    }

    return this.props.children;
  }
}
