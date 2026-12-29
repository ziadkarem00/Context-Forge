import {
  FolderOpen,
  GitBranch,
  Keyboard,
  Moon,
  PanelLeft,
  PanelRight,
  RefreshCw,
  Settings,
  Sun,
} from 'lucide-react';
import { BrandLogo } from './BrandLogo';
import type { ScanReport } from '../types';

interface TopBarProps {
  scan: ScanReport | null;
  scanning: boolean;
  theme: 'dark' | 'light';
  showLeftPanel: boolean;
  showRightPanel: boolean;
  onToggleLeftPanel: () => void;
  onToggleRightPanel: () => void;
  onOpenFolder: () => void;
  onRefresh: () => void;
  onToggleTheme: () => void;
  onOpenSettings: () => void;
  onOpenShortcuts: () => void;
}

export function TopBar({
  scan,
  scanning,
  theme,
  showLeftPanel,
  showRightPanel,
  onToggleLeftPanel,
  onToggleRightPanel,
  onOpenFolder,
  onRefresh,
  onToggleTheme,
  onOpenSettings,
  onOpenShortcuts,
}: TopBarProps) {
  return (
    <header className="topbar">
      <div className="topbar-left">
        <div className="brand">
          <BrandLogo size={24} />
          <span>Context Forge</span>
          <span className="brand-tag">Offline</span>
        </div>
        {scan && (
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onToggleLeftPanel}
            title={showLeftPanel ? 'Hide files panel' : 'Show files panel'}
            aria-label={showLeftPanel ? 'Hide files panel' : 'Show files panel'}
          >
            <PanelLeft size={16} />
          </button>
        )}
      </div>

      <div className="topbar-center">
        <div className="repo-pill" title={scan?.rootPath ?? 'No repository selected'}>
          <FolderOpen size={14} />
          <span className="repo-pill-path">
            {scan ? scan.rootPath : 'Select a local repository folder to begin'}
          </span>
          {scan?.git.isGitRepo && (
            <span
              className={`git-badge ${scan.git.changedCount > 0 ? 'git-badge-dirty' : ''}`}
              title={`Git branch ${scan.git.branch ?? 'HEAD'} (${scan.git.changedCount} changed)`}
            >
              <GitBranch size={11} />
              {scan.git.branch ?? 'HEAD'}
              {scan.git.changedCount > 0 ? ` · ${scan.git.changedCount}` : ''}
            </span>
          )}
        </div>
        <button type="button" className="btn" onClick={onOpenFolder} title="Open folder (Ctrl+O)">
          <FolderOpen size={14} />
          Open
        </button>
        <button
          type="button"
          className="btn btn-icon"
          onClick={onRefresh}
          disabled={!scan || scanning}
          title="Refresh workspace (Ctrl+R)"
          aria-label="Refresh workspace"
        >
          <RefreshCw size={14} className={scanning ? 'spin' : ''} />
        </button>
      </div>

      <div className="topbar-right">
        {scan && (
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onToggleRightPanel}
            title={showRightPanel ? 'Hide budget panel' : 'Show budget panel'}
            aria-label={showRightPanel ? 'Hide budget panel' : 'Show budget panel'}
          >
            <PanelRight size={16} />
          </button>
        )}
        <button
          type="button"
          className="btn btn-ghost btn-icon"
          onClick={onToggleTheme}
          title={`Switch to ${theme === 'dark' ? 'light' : 'dark'} theme`}
          aria-label={`Switch to ${theme === 'dark' ? 'light' : 'dark'} theme`}
        >
          {theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
        </button>
        <button
          type="button"
          className="btn btn-ghost btn-icon"
          onClick={onOpenShortcuts}
          title="Keyboard shortcuts (?)"
          aria-label="Keyboard shortcuts"
        >
          <Keyboard size={15} />
        </button>
        <button
          type="button"
          className="btn btn-ghost btn-icon"
          onClick={onOpenSettings}
          title="Settings (Ctrl+,)"
          aria-label="Settings"
        >
          <Settings size={15} />
        </button>
      </div>
    </header>
  );
}
