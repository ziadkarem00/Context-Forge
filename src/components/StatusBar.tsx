import { AlertTriangle, Check, Copy, Download, FolderOutput, XCircle } from 'lucide-react';
import type { ScanProgress } from '../types';

interface StatusBarProps {
  scanning: boolean;
  progress: ScanProgress | null;
  statusMessage: string;
  warningCount: number;
  hasArtifact: boolean;
  hasStaleChanges: boolean;
  onCancelScan: () => void;
  onCopy: () => void;
  onSave: () => void;
  onExportSplit: () => void;
  copiedJustNow: boolean;
  onOpenWarningsTab: () => void;
}

export function StatusBar({
  scanning,
  progress,
  statusMessage,
  warningCount,
  hasArtifact,
  hasStaleChanges,
  onCancelScan,
  onCopy,
  onSave,
  onExportSplit,
  copiedJustNow,
  onOpenWarningsTab,
}: StatusBarProps) {
  return (
    <footer className="statusbar">
      <div className="statusbar-left">
        {scanning ? (
          <>
            <span className="status-msg mono">
              Scanning…{' '}
              {progress
                ? `${progress.scannedEntries} entries (${progress.eligibleFiles} eligible)`
                : ''}
            </span>
            <button type="button" className="btn btn-sm btn-danger" onClick={onCancelScan}>
              <XCircle size={12} />
              Cancel
            </button>
          </>
        ) : (
          <span className="status-msg" role="status" aria-live="polite">
            {statusMessage}
          </span>
        )}
        {warningCount > 0 && !scanning && (
          <button
            type="button"
            className="btn btn-sm"
            style={{ color: 'var(--warn)', borderColor: 'var(--accent-border)' }}
            onClick={onOpenWarningsTab}
          >
            <AlertTriangle size={12} />
            {warningCount} warning{warningCount === 1 ? '' : 's'}
          </button>
        )}
      </div>

      <div className="statusbar-right">
        <button
          type="button"
          className="btn btn-sm"
          onClick={onExportSplit}
          disabled={!hasArtifact || scanning}
          title="Export selection split across numbered budget-sized bundles + JSON manifest"
        >
          <FolderOutput size={12} />
          Split Export
        </button>
        <button
          type="button"
          className="btn btn-sm"
          onClick={onCopy}
          disabled={!hasArtifact || scanning}
          title="Copy exact previewed bundle to clipboard (Ctrl+Shift+C)"
        >
          {copiedJustNow ? <Check size={12} style={{ color: 'var(--ok)' }} /> : <Copy size={12} />}
          {copiedJustNow ? 'Copied' : 'Copy Bundle'}
        </button>
        <button
          type="button"
          className="btn btn-sm btn-primary"
          onClick={onSave}
          disabled={!hasArtifact || scanning}
          title={
            hasStaleChanges
              ? 'Files changed since scan — refresh recommended before saving'
              : 'Save bundle to file (Ctrl+S)'
          }
        >
          <Download size={12} />
          Save Bundle
        </button>
      </div>
    </footer>
  );
}
