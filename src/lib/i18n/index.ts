import { init, register, addMessages, getLocaleFromNavigator } from 'svelte-i18n';
import en from './locales/en.json';

// keep english bundled so $_() has something before any lazy locale lands
addMessages('en', en);

// rest are lazy imports
register('es', () => import('./locales/es.json'));
register('fr', () => import('./locales/fr.json'));
register('de', () => import('./locales/de.json'));
register('zh', () => import('./locales/zh.json'));
register('ja', () => import('./locales/ja.json'));
register('pt', () => import('./locales/pt.json'));
register('ko', () => import('./locales/ko.json'));
register('ru', () => import('./locales/ru.json'));
register('it', () => import('./locales/it.json'));
register('nl', () => import('./locales/nl.json'));
register('pl', () => import('./locales/pl.json'));
register('tr', () => import('./locales/tr.json'));
register('sv', () => import('./locales/sv.json'));
register('ar', () => import('./locales/ar.json'));
register('hi', () => import('./locales/hi.json'));

export function initI18n() {
  init({
    fallbackLocale: 'en',
    initialLocale: localStorage.getItem('docsee-language') || getLocaleFromNavigator() || 'en',
  });
}
