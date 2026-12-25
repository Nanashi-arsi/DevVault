/** Translation layer: English and Russian dictionaries, a current language, and DOM helpers. */

export type Lang = "en" | "ru";

const EN = {
  "brand.name": "Dev Vault",
  "nav.home": "Home",
  "nav.databases": "Databases",
  "nav.code": "Code",
  "nav.commands": "Commands",
  "nav.ideas": "Ideas",
  "nav.errors": "Errors",
  "nav.docs": "Docs",
  "nav.checklists": "Checklists",
  "nav.tags": "Tags",
  "nav.settings": "Settings",
  "empty.tagline": "Your offline developer second brain.",
  "kind.code.one": "Code",
  "kind.code.many": "Code",
  "kind.command.one": "Command",
  "kind.command.many": "Commands",
  "kind.error.one": "Error",
  "kind.error.many": "Errors",
  "kind.doc.one": "Doc",
  "kind.doc.many": "Docs",
  "kind.checklist.one": "Checklist",
  "kind.checklist.many": "Checklists",
  "term.title": "Title",
  "term.description": "Description",
  "term.language": "Language",
  "term.code": "Code",
  "term.command": "Command",
  "term.shell": "Shell",
  "term.error": "Error",
  "term.solution": "Solution",
  "term.url": "URL",
  "term.notes": "Notes",
  "term.items": "Items",
  "term.tags": "Tags",
  "hint.commandExample": "For example: git status",
  "hint.errorMessage": "Error message",
  "hint.fix": "What fixed it",
  "hint.itemsPerLine": "One item per line",
  "hint.shortDescription": "Short description",
  "hint.tagsLabel": "Tags (comma separated)",
  "action.new": "+ New card",
  "action.edit": "Edit",
  "action.delete": "Delete",
  "action.confirmDelete": "Confirm delete",
  "action.cancel": "Cancel",
  "action.save": "Save",
  "action.close": "Close",
  "action.showCode": "Show code",
  "action.copy": "Copy",
  "action.copied": "Copied",
  "action.copyFailed": "Copy failed",
  "form.newTitle": "New {kind}",
  "form.editTitle": "Edit {kind}",
  "form.titleRequired": "Title is required.",
  "detail.noDescription": "No description.",
  "detail.updated": "Updated {date}",
  "list.search": "Search {name}",
  "list.filterLabel": "Filter by tag",
  "list.all": "All",
  "list.emptyFiltered": "Nothing matches this search.",
  "list.empty": "Nothing here yet. Create a card to get started.",
  "error.load": "Could not load: {error}",
  "home.overview": "Overview",
  "home.recent": "Recently updated",
  "home.empty": "Your vault is empty. Create a card to get started.",
  "tags.none": "No tags yet.",
  "tags.selectPrompt": "Select a tag to see its cards.",
  "tags.noCards": "No cards carry this tag.",
  "search.placeholder": "Search everything (Ctrl+K)",
  "search.empty": "No results.",
  "settings.title": "Settings",
  "settings.data": "Data",
  "settings.dataHint": "Back up every card to JSON, or export and import Markdown files. Imports never remove existing cards.",
  "settings.exportJson": "Export JSON",
  "settings.exportMarkdown": "Export Markdown",
  "settings.importJson": "Import JSON",
  "settings.importFolder": "Import folder",
  "settings.inbox": "Inbox",
  "settings.inboxHint": "Drop .md or .json files into the inbox folder, then scan. Files with content already in the vault are skipped.",
  "settings.inboxDefault": "Default folder inside the app data directory",
  "settings.chooseInbox": "Choose inbox folder",
  "settings.useDefaultInbox": "Use default inbox",
  "settings.scanInbox": "Scan inbox",
  "settings.autoScan": "Scan the inbox at startup",
  "settings.language": "Language",
  "settings.languageHint": "The interface language. Applies immediately and is saved.",
  "settings.theme": "Theme",
  "settings.themeDark": "Dark. The only theme for now.",
  "settings.shortcuts": "Shortcuts",
  "settings.shortcutSearch": "Ctrl+K: search everything",
  "settings.shortcutNew": "Ctrl+N: new card in the current section",
  "settings.shortcutSave": "Ctrl+S: save in a form",
  "settings.shortcutClose": "Esc: close a dialog",
  "settings.backupSaved": "Backup saved.",
  "settings.exported": "Exported {count} Markdown files.",
  "settings.inboxUpdated": "Inbox folder updated.",
  "settings.inboxReset": "Inbox folder reset to the default.",
  "settings.autoScanOn": "The inbox will be scanned at startup.",
  "settings.autoScanOff": "Startup scan is off.",
  "settings.error": "Something went wrong: {error}",
  "dialog.exportFolder": "Choose export folder",
  "dialog.importFolder": "Choose folder to import",
  "dialog.inboxFolder": "Choose inbox folder",
  "report.importJson": "Import JSON",
  "report.importFolder": "Import folder",
  "report.scanInbox": "Scan inbox",
  "report.line": "{label}: {imported} imported, {updated} updated, {skipped} skipped, {failed} failed.",
  "detail.noSolution": "No solution recorded.",
  "detail.noNotes": "No notes.",
  "detail.noItems": "No items.",
  "checklist.progress": "{done}/{total} done",
} as const;

export type MessageKey = keyof typeof EN;

const RU: Record<MessageKey, string> = {
  "brand.name": "Dev Vault",
  "nav.home": "Главная",
  "nav.databases": "Базы данных",
  "nav.code": "Код",
  "nav.commands": "Команды",
  "nav.ideas": "Идеи",
  "nav.errors": "Ошибки",
  "nav.docs": "Документы",
  "nav.checklists": "Чек-листы",
  "nav.tags": "Теги",
  "nav.settings": "Настройки",
  "empty.tagline": "Офлайн-хранилище знаний разработчика.",
  "kind.code.one": "Код",
  "kind.code.many": "Код",
  "kind.command.one": "Команда",
  "kind.command.many": "Команды",
  "kind.error.one": "Ошибка",
  "kind.error.many": "Ошибки",
  "kind.doc.one": "Документ",
  "kind.doc.many": "Документы",
  "kind.checklist.one": "Чек-лист",
  "kind.checklist.many": "Чек-листы",
  "term.title": "Название",
  "term.description": "Описание",
  "term.language": "Язык",
  "term.code": "Код",
  "term.command": "Команда",
  "term.shell": "Оболочка",
  "term.error": "Ошибка",
  "term.solution": "Решение",
  "term.url": "URL",
  "term.notes": "Заметки",
  "term.items": "Пункты",
  "term.tags": "Теги",
  "hint.commandExample": "Например: git status",
  "hint.errorMessage": "Текст ошибки",
  "hint.fix": "Что помогло",
  "hint.itemsPerLine": "По одному пункту в строке",
  "hint.shortDescription": "Краткое описание",
  "hint.tagsLabel": "Теги (через запятую)",
  "action.new": "+ Новая карточка",
  "action.edit": "Изменить",
  "action.delete": "Удалить",
  "action.confirmDelete": "Подтвердить удаление",
  "action.cancel": "Отмена",
  "action.save": "Сохранить",
  "action.close": "Закрыть",
  "action.showCode": "Показать код",
  "action.copy": "Копировать",
  "action.copied": "Скопировано",
  "action.copyFailed": "Не удалось",
  "form.newTitle": "Создание: {kind}",
  "form.editTitle": "Изменение: {kind}",
  "form.titleRequired": "Укажите название.",
  "detail.noDescription": "Описания нет.",
  "detail.updated": "Обновлено {date}",
  "list.search": "Поиск: {name}",
  "list.filterLabel": "Фильтр по тегу",
  "list.all": "Все",
  "list.emptyFiltered": "Ничего не найдено.",
  "list.empty": "Здесь пока пусто. Создайте первую карточку.",
  "error.load": "Не удалось загрузить: {error}",
  "home.overview": "Обзор",
  "home.recent": "Недавно обновлённые",
  "home.empty": "Хранилище пусто. Создайте первую карточку.",
  "tags.none": "Тегов пока нет.",
  "tags.selectPrompt": "Выберите тег, чтобы увидеть карточки.",
  "tags.noCards": "У карточек нет этого тега.",
  "search.placeholder": "Поиск по всему (Ctrl+K)",
  "search.empty": "Ничего не найдено.",
  "settings.title": "Настройки",
  "settings.data": "Данные",
  "settings.dataHint": "Резервная копия всех карточек в JSON или экспорт и импорт Markdown. Импорт никогда не удаляет существующие карточки.",
  "settings.exportJson": "Экспорт JSON",
  "settings.exportMarkdown": "Экспорт Markdown",
  "settings.importJson": "Импорт JSON",
  "settings.importFolder": "Импорт из папки",
  "settings.inbox": "Входящие",
  "settings.inboxHint": "Положите в папку входящих файлы .md или .json и проверьте её. Файлы с уже сохранённым содержимым пропускаются.",
  "settings.inboxDefault": "Папка по умолчанию в данных приложения",
  "settings.chooseInbox": "Выбрать папку входящих",
  "settings.useDefaultInbox": "Папка по умолчанию",
  "settings.scanInbox": "Проверить входящие",
  "settings.autoScan": "Проверять входящие при запуске",
  "settings.language": "Язык",
  "settings.languageHint": "Язык интерфейса. Применяется сразу и сохраняется.",
  "settings.theme": "Тема",
  "settings.themeDark": "Тёмная. Пока единственная тема.",
  "settings.shortcuts": "Горячие клавиши",
  "settings.shortcutSearch": "Ctrl+K: поиск по всему",
  "settings.shortcutNew": "Ctrl+N: новая карточка в текущем разделе",
  "settings.shortcutSave": "Ctrl+S: сохранить в форме",
  "settings.shortcutClose": "Esc: закрыть окно",
  "settings.backupSaved": "Резервная копия сохранена.",
  "settings.exported": "Экспортировано файлов Markdown: {count}.",
  "settings.inboxUpdated": "Папка входящих обновлена.",
  "settings.inboxReset": "Папка входящих сброшена на значение по умолчанию.",
  "settings.autoScanOn": "Входящие будут проверяться при запуске.",
  "settings.autoScanOff": "Проверка при запуске выключена.",
  "settings.error": "Что-то пошло не так: {error}",
  "dialog.exportFolder": "Выберите папку для экспорта",
  "dialog.importFolder": "Выберите папку для импорта",
  "dialog.inboxFolder": "Выберите папку входящих",
  "report.importJson": "Импорт JSON",
  "report.importFolder": "Импорт из папки",
  "report.scanInbox": "Проверка входящих",
  "report.line": "{label}: добавлено {imported}, обновлено {updated}, пропущено {skipped}, с ошибками {failed}.",
  "detail.noSolution": "Решение не записано.",
  "detail.noNotes": "Заметок нет.",
  "detail.noItems": "Пунктов нет.",
  "checklist.progress": "выполнено {done} из {total}",
};

const DICTS: Record<Lang, Record<MessageKey, string>> = { en: EN, ru: RU };
const LANGS: Lang[] = ["en", "ru"];

let current: Lang = "en";
const listeners = new Set<() => void>();

export function isLang(value: string): value is Lang {
  return (LANGS as string[]).includes(value);
}

export function getLang(): Lang {
  return current;
}

/** Sets the language, updates static text, and notifies listeners so views can re-render. */
export function setLang(lang: Lang): void {
  if (lang === current) return;
  current = lang;
  document.documentElement.lang = lang;
  translateDocument();
  listeners.forEach((listener) => listener());
}

export function onLangChange(listener: () => void): void {
  listeners.add(listener);
}

/** Translates `{name}` placeholders. Missing values stay as written. */
export function t(key: MessageKey, vars: Record<string, string | number> = {}): string {
  const template = DICTS[current][key];
  return template.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in vars ? String(vars[name]) : match,
  );
}

/** Locale used for dates and number formatting. */
export function localeTag(): string {
  return current === "ru" ? "ru-RU" : "en-US";
}

/** Updates elements marked with data-i18n (text), data-i18n-placeholder, and data-i18n-aria. */
export function translateDocument(root: ParentNode = document): void {
  root.querySelectorAll<HTMLElement>("[data-i18n]").forEach((node) => {
    node.textContent = t(node.dataset.i18n as MessageKey);
  });
  root.querySelectorAll<HTMLElement>("[data-i18n-placeholder]").forEach((node) => {
    node.setAttribute("placeholder", t(node.dataset.i18nPlaceholder as MessageKey));
  });
  root.querySelectorAll<HTMLElement>("[data-i18n-aria]").forEach((node) => {
    node.setAttribute("aria-label", t(node.dataset.i18nAria as MessageKey));
  });
}
