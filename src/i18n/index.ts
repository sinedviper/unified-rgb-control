import type { ReactNode } from 'react';
import { create } from 'zustand';
import type { Language } from '@/services/backend';
import { errors as ruErrors, names as ruNames, texts as ruTexts } from './ru';
import { errors as ukErrors, names as ukNames, texts as ukTexts } from './uk';

/** The English text, which is also its name. {parts} are filled in. */
export type Text = keyof typeof ruTexts;
type Values = Record<string, string | number>;

const LANGUAGES = {
  en: null,
  ru: { texts: ruTexts, names: ruNames, errors: ruErrors },
  uk: { texts: ukTexts, names: ukNames, errors: ukErrors },
};

const useLanguageStore = create<{ language: Language }>(() => ({
  language: 'en',
}));

/** Makes a component, and all it contains, follow the language. */
export const useLanguage = () => useLanguageStore((state) => state.language);

export function setPageLanguage(language: Language) {
  document.documentElement.lang = language;
  useLanguageStore.setState({ language });
}

const language = () => useLanguageStore.getState().language;
const dictionary = () => LANGUAGES[language()];

function fill(text: string, values: Values) {
  return text.replace(/\{(\w+)\}/g, (part, name: string) =>
    String(values[name] ?? part),
  );
}

export function t(text: Text, values: Values = {}): string {
  return fill(dictionary()?.texts[text] ?? text, values);
}

/** The same with parts that are more than text. */
export function rich(text: Text, values: Record<string, ReactNode>) {
  // Every second piece is the name of a part.
  return t(text)
    .split(/\{(\w+)\}/)
    .map((piece, index) => (index % 2 ? values[piece] : piece));
}

/** For labels that stand outside of components. */
export function tOptions<T extends { label: Text }>(options: T[]) {
  return options.map((option) => ({ ...option, label: t(option.label) }));
}

/** A word that comes from Rust or a website, such as the name of an effect. */
export function tName(name: string): string {
  const names: Record<string, string> | undefined = dictionary()?.names;
  return names?.[name] ?? name;
}

export function formatNumber(value: number, digits = 0) {
  return value.toLocaleString(language(), {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
}

/** English error messages of Rust, and what they look like when filled in. */
const PATTERNS = Object.keys(ruErrors).map((text) => {
  const parts = [...text.matchAll(/\{(\w+)\}/g)].map(([, name]) => name);
  const pattern = text
    .split(/\{\w+\}/)
    .map((piece) => piece.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
    .join('([^]*?)');
  return { text, parts, pattern: new RegExp(`^${pattern}$`) };
});

/**
 * Errors stay English until they are shown, so that the log is readable and
 * they follow the language. Parts called {error} can be messages themselves.
 */
export function errorText(message: string): string {
  const errors: Record<string, string> | undefined = dictionary()?.errors;
  if (!errors) return message;
  for (const { text, parts, pattern } of PATTERNS) {
    const found = pattern.exec(message);
    if (!found) continue;
    const values = parts.map((part, index): [string, string] => {
      const value = found[index + 1];
      if (part === 'error') return [part, errorText(value)];
      return [part, part === 'effect' ? tName(value) : value];
    });
    return fill(errors[text], Object.fromEntries(values));
  }
  return message;
}
