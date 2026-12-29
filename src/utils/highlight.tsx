import React from 'react';
import type { ExportFormat } from '../types';

/**
 * Lightweight, zero-dependency, XSS-safe local syntax highlighting for export previews.
 * Renders React spans (never innerHTML) so untrusted repository content can never inject scripts or HTML.
 */
export function renderHighlightedLine(line: string, format: ExportFormat): React.ReactNode {
  if (line.includes('[REDACTED:')) {
    const parts = line.split(/(\[REDACTED:[A-Z0-9_]+\])/g);
    return parts.map((part, i) =>
      part.startsWith('[REDACTED:') ? (
        <span key={i} className="hl-redacted">
          {part}
        </span>
      ) : (
        <React.Fragment key={i}>{part}</React.Fragment>
      ),
    );
  }

  if (line.includes('[... TRUNCATED:')) {
    return <span className="hl-truncated">{line}</span>;
  }

  if (format === 'markdown') {
    if (/^#{1,6}\s/.test(line)) {
      return <span className="hl-heading">{line}</span>;
    }
    if (/^`{3,}/.test(line)) {
      return <span className="hl-fence">{line}</span>;
    }
    if (/^>\s/.test(line)) {
      return <span className="hl-comment">{line}</span>;
    }
    if (/^_Language:.*_$/.test(line)) {
      return <span className="hl-meta">{line}</span>;
    }
  }

  if (format === 'xml') {
    if (/^\s*<\/?[a-zA-Z_][\w\-:]*/.test(line)) {
      const parts = line.split(/(<\/?[a-zA-Z_][\w\-:]*|\/?>)/g);
      return parts.map((part, i) =>
        /^<\/?[a-zA-Z_]/.test(part) || part === '>' || part === '/>' ? (
          <span key={i} className="hl-tag">
            {part}
          </span>
        ) : (
          <React.Fragment key={i}>{part}</React.Fragment>
        ),
      );
    }
  }

  if (format === 'json') {
    const m = line.match(/^(\s*)"([^"]+)":(\s*)(.*)$/);
    if (m) {
      return (
        <>
          {m[1]}
          <span className="hl-key">"{m[2]}"</span>:{m[3]}
          <span className="hl-val">{m[4]}</span>
        </>
      );
    }
  }

  if (format === 'plain_text') {
    if (/^===\s/.test(line) || /^---\s/.test(line)) {
      return <span className="hl-heading">{line}</span>;
    }
  }

  return line;
}
