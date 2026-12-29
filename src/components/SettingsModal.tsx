import { useState } from 'react';
import { X } from 'lucide-react';
import type { AppSettings, ExportFormat, TokenizerMode } from '../types';

interface SettingsModalProps {
  settings: AppSettings;
  onClose: () => void;
  onSave: (next: AppSettings) => void;
}

export function SettingsModal({ settings, onClose, onSave }: SettingsModalProps) {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [globsText, setGlobsText] = useState(settings.customExcludeGlobs.join('\n'));

  const handleSave = () => {
    const customExcludeGlobs = globsText
      .split(/\r?\n/)
      .map((s) => s.trim())
      .filter(Boolean);
    onSave({ ...draft, customExcludeGlobs });
  };

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
    >
      <div className="modal">
        <div className="modal-header">
          <h2 id="settings-title">Settings</h2>
          <button
            type="button"
            className="btn btn-ghost btn-icon"
            onClick={onClose}
            aria-label="Close settings"
          >
            <X size={16} />
          </button>
        </div>

        <div className="modal-body">
          <div className="field">
            <label className="field-label" htmlFor="set-theme">
              Theme
            </label>
            <select
              id="set-theme"
              className="select"
              value={draft.theme}
              onChange={(e) => setDraft({ ...draft, theme: e.target.value as 'dark' | 'light' })}
            >
              <option value="dark">Dark Graphite (default)</option>
              <option value="light">Light Slate</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="set-format">
              Default export format
            </label>
            <select
              id="set-format"
              className="select"
              value={draft.defaultFormat}
              onChange={(e) =>
                setDraft({ ...draft, defaultFormat: e.target.value as ExportFormat })
              }
            >
              <option value="markdown">Markdown</option>
              <option value="xml">XML</option>
              <option value="json">JSON</option>
              <option value="plain_text">Plain text</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="set-tok">
              Default token estimator
            </label>
            <select
              id="set-tok"
              className="select"
              value={draft.defaultTokenizer}
              onChange={(e) =>
                setDraft({ ...draft, defaultTokenizer: e.target.value as TokenizerMode })
              }
            >
              <option value="heuristic_chars_div4">Fast heuristic (chars / 4, approx.)</option>
              <option value="cl100k_base">cl100k_base (offline BPE)</option>
              <option value="o200k_base">o200k_base (offline BPE)</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="set-max-size">
              Max file size limit (KB)
            </label>
            <input
              id="set-max-size"
              type="number"
              min={64}
              max={20480}
              className="input mono"
              value={Math.round(draft.defaultMaxFileSizeBytes / 1024)}
              onChange={(e) =>
                setDraft({
                  ...draft,
                  defaultMaxFileSizeBytes: Math.max(64, Number(e.target.value) || 2048) * 1024,
                })
              }
            />
          </div>

          <label className="toggle-row">
            <span>Respect nested .gitignore rules</span>
            <input
              type="checkbox"
              checked={draft.respectGitignore}
              onChange={(e) => setDraft({ ...draft, respectGitignore: e.target.checked })}
            />
          </label>
          <label className="toggle-row">
            <span>Exclude default dependency/build dirs</span>
            <input
              type="checkbox"
              checked={draft.excludeDefaultDirs}
              onChange={(e) => setDraft({ ...draft, excludeDefaultDirs: e.target.checked })}
            />
          </label>
          <label className="toggle-row">
            <span>Exclude sensitive secret paths (.env, keys)</span>
            <input
              type="checkbox"
              checked={draft.excludeSecretPaths}
              onChange={(e) => setDraft({ ...draft, excludeSecretPaths: e.target.checked })}
            />
          </label>
          <label className="toggle-row">
            <span>Enable secret redaction by default</span>
            <input
              type="checkbox"
              checked={draft.defaultRedactSecrets}
              onChange={(e) => setDraft({ ...draft, defaultRedactSecrets: e.target.checked })}
            />
          </label>

          <div className="field">
            <label className="field-label" htmlFor="set-globs">
              Custom exclude globs (one per line)
            </label>
            <textarea
              id="set-globs"
              className="textarea mono"
              placeholder={'*.snap\ngenerated/**\n*.log'}
              value={globsText}
              onChange={(e) => setGlobsText(e.target.value)}
            />
          </div>

          <div className="disclaimer-note">
            Settings are stored locally on your machine with no telemetry or cloud sync. Changing
            scan rules takes effect on the next workspace refresh.
          </div>
        </div>

        <div className="modal-footer">
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="btn btn-primary" onClick={handleSave}>
            Save Settings
          </button>
        </div>
      </div>
    </div>
  );
}
