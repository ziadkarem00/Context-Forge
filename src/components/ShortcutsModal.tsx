import { X } from 'lucide-react';

interface ShortcutsModalProps {
  onClose: () => void;
}

const SHORTCUTS = [
  ['Ctrl + O', 'Open repository folder'],
  ['Ctrl + R', 'Refresh / rescan active repository'],
  ['Ctrl + K', 'Focus file path filter'],
  ['Ctrl + Shift + C', 'Copy exact previewed bundle to clipboard'],
  ['Ctrl + S', 'Save context bundle to file'],
  ['Ctrl + ,', 'Open settings'],
  ['?', 'Show keyboard shortcuts'],
  ['Esc', 'Close active modal'],
];

export function ShortcutsModal({ onClose }: ShortcutsModalProps) {
  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="shortcuts-title"
    >
      <div className="modal" style={{ maxWidth: 440 }}>
        <div className="modal-header">
          <h2 id="shortcuts-title">Keyboard Shortcuts</h2>
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onClose}
            aria-label="Close shortcuts"
          >
            <X size={16} />
          </button>
        </div>
        <div className="modal-body">
          {SHORTCUTS.map(([keys, desc]) => (
            <div key={keys} className="card-row" style={{ padding: '4px 0' }}>
              <span style={{ color: 'var(--text-secondary)' }}>{desc}</span>
              <kbd>{keys}</kbd>
            </div>
          ))}
        </div>
        <div className="modal-footer">
          <button type="button" className="btn" onClick={onClose}>
            Close
          </button>
        </div>
      </div>
    </div>
  );
}
