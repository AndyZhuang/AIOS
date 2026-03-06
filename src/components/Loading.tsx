import { Loader2 } from 'lucide-react';

interface LoadingProps {
  size?: 'sm' | 'md' | 'lg';
  text?: string;
  fullScreen?: boolean;
}

export function Loading({ size = 'md', text, fullScreen = false }: LoadingProps) {
  const sizeMap = { sm: 20, md: 32, lg: 48 };
  const spinnerSize = sizeMap[size];

  const content = (
    <div className={`loading-container ${fullScreen ? 'fullscreen' : ''}`}>
      <Loader2 size={spinnerSize} className="spinner" />
      {text && <p className="loading-text">{text}</p>}
      <style>{`
        .loading-container {
          display: flex;
          flex-direction: column;
          align-items: center;
          justify-content: center;
          gap: 12px;
          padding: 20px;
        }
        .loading-container.fullscreen {
          min-height: 300px;
        }
        .spinner {
          animation: spin 1s linear infinite;
          color: var(--accent-primary);
        }
        @keyframes spin {
          from { transform: rotate(0deg); }
          to { transform: rotate(360deg); }
        }
        .loading-text {
          color: var(--text-secondary);
          font-size: 14px;
        }
      `}</style>
    </div>
  );

  return content;
}

interface SkeletonProps {
  width?: string;
  height?: string;
  borderRadius?: string;
}

export function Skeleton({ width = '100%', height = '20px', borderRadius = '4px' }: SkeletonProps) {
  return (
    <div 
      className="skeleton" 
      style={{ width, height, borderRadius }}
    />
  );
}

export function CardSkeleton() {
  return (
    <div className="card-skeleton">
      <Skeleton height="32px" width="60%" />
      <Skeleton height="16px" width="80%" />
      <Skeleton height="16px" width="60%" />
      <div className="skeleton-actions">
        <Skeleton height="36px" width="100px" borderRadius="8px" />
        <Skeleton height="36px" width="100px" borderRadius="8px" />
      </div>
      <style>{`
        .card-skeleton {
          background: var(--bg-secondary);
          border: 1px solid var(--border-color);
          border-radius: var(--border-radius);
          padding: 20px;
          display: flex;
          flex-direction: column;
          gap: 12px;
        }
        .skeleton-actions {
          display: flex;
          gap: 8px;
          margin-top: 8px;
        }
        .skeleton {
          background: linear-gradient(90deg, var(--bg-tertiary) 25%, var(--bg-elevated) 50%, var(--bg-tertiary) 75%);
          background-size: 200% 100%;
          animation: shimmer 1.5s infinite;
        }
        @keyframes shimmer {
          0% { background-position: 200% 0; }
          100% { background-position: -200% 0; }
        }
      `}</style>
    </div>
  );
}
