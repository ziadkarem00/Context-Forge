import { FolderOpen, Gauge, GitBranch, Lock, Play, ShieldCheck } from 'lucide-react';
import { BrandLogo } from './BrandLogo';

interface OnboardingViewProps {
  recentFolders: string[];
  scanning: boolean;
  isDragOver: boolean;
  error: string | null;
  onOpenFolder: () => void;
  onOpenSample: () => void;
  onOpenRecent: (path: string) => void;
}

export function OnboardingView({
  recentFolders,
  scanning,
  isDragOver,
  error,
  onOpenFolder,
  onOpenSample,
  onOpenRecent,
}: OnboardingViewProps) {
  return (
    <main className="onboarding">
      <div className="onboarding-card">
        <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
          <BrandLogo size={42} />
          <div>
            <h1>Context Forge</h1>
            <p style={{ fontSize: 12.5 }}>
              Offline codebase context bundler · Rust core · Zero accounts or uploads
            </p>
          </div>
        </div>

        <p>
          Select a local repository, choose the exact files you need, verify the context budget,
          redact sensitive values, preview the exact exported bytes, and copy or save a clean
          Markdown, XML, JSON, or plain text bundle.
        </p>

        {error && (
          <div
            className="banner banner-danger"
            style={{ borderRadius: 6, border: '1px solid rgba(224,92,77,0.35)' }}
          >
            <span>{error}</span>
          </div>
        )}

        <div className={`drop-zone ${isDragOver ? 'drop-zone-active' : ''}`}>
          <FolderOpen size={24} style={{ color: 'var(--accent)' }} />
          <div style={{ fontWeight: 600 }}>Open a local repository or drop a folder here</div>
          <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>
            Reads are strictly bounded to the folder you choose. Nothing is ever modified or
            uploaded.
          </div>
          <div
            style={{
              display: 'flex',
              gap: 8,
              marginTop: 4,
              flexWrap: 'wrap',
              justifyContent: 'center',
            }}
          >
            <button
              type="button"
              className="btn btn-primary"
              onClick={onOpenFolder}
              disabled={scanning}
            >
              <FolderOpen size={14} />
              Choose Folder
            </button>
            <button type="button" className="btn" onClick={onOpenSample} disabled={scanning}>
              <Play size={14} />
              Load Sample Repo
            </button>
          </div>
        </div>

        <div className="feature-grid">
          <div className="feature-item">
            <ShieldCheck size={16} style={{ color: 'var(--ok)', flexShrink: 0, marginTop: 1 }} />
            <div>
              <strong>Boundary & Secret Safety</strong>
              Respects .gitignore, skips binaries & symlinks, excludes .env/keys, and redacts
              detected patterns.
            </div>
          </div>
          <div className="feature-item">
            <Gauge size={16} style={{ color: 'var(--accent)', flexShrink: 0, marginTop: 1 }} />
            <div>
              <strong>Exact Byte & Token Budgeting</strong>
              Includes tree/header overhead, offline cl100k/o200k or fast heuristic estimates, and
              split bundles.
            </div>
          </div>
          <div className="feature-item">
            <GitBranch
              size={16}
              style={{ color: 'var(--text-secondary)', flexShrink: 0, marginTop: 1 }}
            />
            <div>
              <strong>Read-Only Git Awareness</strong>
              Highlights changed files and exports safe read-only diffs with zero hooks or writes.
            </div>
          </div>
          <div className="feature-item">
            <Lock
              size={16}
              style={{ color: 'var(--text-secondary)', flexShrink: 0, marginTop: 1 }}
            />
            <div>
              <strong>100% Local & Offline</strong>
              No telemetry, no API keys, no remote fonts, and no silent network requests.
            </div>
          </div>
        </div>

        {recentFolders.length > 0 && (
          <div className="section">
            <div className="section-label">Recent Folders</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
              {recentFolders.slice(0, 5).map((folder) => (
                <button
                  key={folder}
                  type="button"
                  className="btn"
                  style={{
                    justifyContent: 'flex-start',
                    fontFamily: 'var(--font-mono)',
                    fontSize: 11.5,
                  }}
                  onClick={() => onOpenRecent(folder)}
                  disabled={scanning}
                  title={folder}
                >
                  <FolderOpen size={13} style={{ flexShrink: 0 }} />
                  <span style={{ overflow: 'hidden', textOverflow: 'ellipsis' }}>{folder}</span>
                </button>
              ))}
            </div>
          </div>
        )}
      </div>
    </main>
  );
}
