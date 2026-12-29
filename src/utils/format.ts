import type { LanguageCategory } from '../types';

export function formatBytes(bytes: number): string {
  if (bytes < 0) {
    return `-${formatBytes(-bytes)}`;
  }
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(kb >= 100 ? 0 : 1)} KB`;
  const mb = kb / 1024;
  if (mb < 1024) return `${mb.toFixed(mb >= 100 ? 0 : 1)} MB`;
  return `${(mb / 1024).toFixed(2)} GB`;
}

export function formatNumber(n: number): string {
  return new Intl.NumberFormat('en-US').format(n);
}

export function formatTokensCompact(tokens: number): string {
  if (tokens >= 1000) {
    const k = tokens / 1000;
    return `${k >= 100 ? k.toFixed(0) : k.toFixed(1)}k`;
  }
  return String(tokens);
}

const LANG_LABELS: Record<LanguageCategory, string> = {
  rust: 'Rust',
  type_script: 'TypeScript',
  java_script: 'JavaScript',
  python: 'Python',
  dart: 'Dart',
  go: 'Go',
  c: 'C',
  cpp: 'C++',
  c_sharp: 'C#',
  java: 'Java',
  kotlin: 'Kotlin',
  swift: 'Swift',
  ruby: 'Ruby',
  php: 'PHP',
  sql: 'SQL',
  shell: 'Shell',
  html: 'HTML',
  css: 'CSS',
  json: 'JSON',
  yaml: 'YAML',
  toml: 'TOML',
  xml: 'XML',
  markdown: 'Markdown',
  other_text: 'Text',
};

export function languageLabel(lang: LanguageCategory): string {
  return LANG_LABELS[lang] ?? 'Text';
}

export function shortSha(sha: string): string {
  return sha.slice(0, 10);
}
