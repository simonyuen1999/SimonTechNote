export type Language = 'en' | 'zh-CN' | 'zh-TW';

export interface LanguageOption {
  code: Language;
  label: string;
  locale: string;
}

export const languageOptions: LanguageOption[] = [
  { code: 'en', label: 'English', locale: 'en' },
  { code: 'zh-CN', label: '简体中文', locale: 'zh-CN' },
  { code: 'zh-TW', label: '繁體中文', locale: 'zh-TW' },
];

export const LANGUAGE_STORAGE_KEY = 'simon-contact-list.language';

export interface Messages {
  appName: string;
  appSubtitle: string;
  contactsHeading: string;
  contactsCount: (count: number) => string;
  addContact: string;
  searchLabel: string;
  searchPlaceholder: string;
  clearSearch: string;
  emptyTitle: string;
  emptyBody: string;
  emptyAction: string;
  noResultsTitle: string;
  noResultsBody: string;
  shortName: string;
  realName: string;
  mobile: string;
  email: string;
  shortNamePlaceholder: string;
  realNamePlaceholder: string;
  mobilePlaceholder: string;
  emailPlaceholder: string;
  formTitleAdd: string;
  formTitleEdit: string;
  formDescription: string;
  save: string;
  saveChanges: string;
  cancel: string;
  edit: string;
  delete: string;
  close: string;
  editAria: (name: string) => string;
  deleteAria: (name: string) => string;
  deleteTitle: string;
  deleteBody: string;
  deleteConfirm: string;
  savedOnDevice: string;
  languageLabel: string;
  runtimeWeb: string;
  runtimeElectron: string;
  runtimeTauri: string;
  errors: {
    shortName: string;
    realName: string;
    mobile: string;
    email: string;
  };
  toastAdded: string;
  toastUpdated: string;
  toastDeleted: string;
}

const english: Messages = {
  appName: 'Contact List',
  appSubtitle: 'Keep names, numbers, and email addresses together.',
  contactsHeading: 'Contacts',
  contactsCount: (count) => (count === 1 ? '1 contact' : `${count} contacts`),
  addContact: 'Add contact',
  searchLabel: 'Search contacts',
  searchPlaceholder: 'Search by name, number, or email',
  clearSearch: 'Clear search',
  emptyTitle: 'No contacts yet',
  emptyBody: 'Add your first contact and keep their details in one place.',
  emptyAction: 'Add your first contact',
  noResultsTitle: 'No contacts found',
  noResultsBody:
    'Try a different search, or clear the search to see all contacts.',
  shortName: 'Short name',
  realName: 'Real name',
  mobile: 'Mobile number',
  email: 'Email',
  shortNamePlaceholder: 'e.g. Alex',
  realNamePlaceholder: 'e.g. Alex Chen',
  mobilePlaceholder: 'e.g. +1 416 555 0123',
  emailPlaceholder: 'e.g. alex@example.com',
  formTitleAdd: 'Add a contact',
  formTitleEdit: 'Edit contact',
  formDescription: 'All fields are required.',
  save: 'Save contact',
  saveChanges: 'Save changes',
  cancel: 'Cancel',
  edit: 'Edit',
  delete: 'Delete',
  close: 'Close',
  editAria: (name) => `Edit ${name}`,
  deleteAria: (name) => `Delete ${name}`,
  deleteTitle: 'Delete this contact?',
  deleteBody:
    'This removes the contact from your list on this device. This cannot be undone.',
  deleteConfirm: 'Delete contact',
  savedOnDevice: 'Saved on this device, not on a shared server.',
  languageLabel: 'Language',
  runtimeWeb: 'Web app',
  runtimeElectron: 'Electron desktop',
  runtimeTauri: 'Tauri 2 desktop',
  errors: {
    shortName: 'Enter a short name.',
    realName: 'Enter a real name.',
    mobile: 'Enter a valid mobile number.',
    email: 'Enter a valid email address.',
  },
  toastAdded: 'Contact added.',
  toastUpdated: 'Contact updated.',
  toastDeleted: 'Contact deleted.',
};

const simplifiedChinese: Messages = {
  appName: '联系人列表',
  appSubtitle: '将姓名、手机号码和电子邮箱集中保存。',
  contactsHeading: '联系人',
  contactsCount: (count) => `共 ${count} 位联系人`,
  addContact: '新增联系人',
  searchLabel: '搜索联系人',
  searchPlaceholder: '按姓名、号码或邮箱搜索',
  clearSearch: '清除搜索',
  emptyTitle: '还没有联系人',
  emptyBody: '添加第一位联系人，将详细信息集中保存在一处。',
  emptyAction: '添加第一位联系人',
  noResultsTitle: '未找到联系人',
  noResultsBody: '请尝试其他关键词，或清除搜索以查看全部联系人。',
  shortName: '简称',
  realName: '全名',
  mobile: '手机号码',
  email: '电子邮箱',
  shortNamePlaceholder: '例如：小明',
  realNamePlaceholder: '例如：陈小明',
  mobilePlaceholder: '例如：+86 138 0013 8000',
  emailPlaceholder: '例如：xiaoming@example.com',
  formTitleAdd: '新增联系人',
  formTitleEdit: '编辑联系人',
  formDescription: '所有字段均为必填项。',
  save: '保存联系人',
  saveChanges: '保存更改',
  cancel: '取消',
  edit: '编辑',
  delete: '删除',
  close: '关闭',
  editAria: (name) => `编辑联系人：${name}`,
  deleteAria: (name) => `删除联系人：${name}`,
  deleteTitle: '删除这位联系人？',
  deleteBody: '此操作会从本设备列表中移除该联系人，且无法撤销。',
  deleteConfirm: '删除联系人',
  savedOnDevice: '数据仅保存在此设备上，不会保存到共享服务器。',
  languageLabel: '语言',
  runtimeWeb: '网页应用',
  runtimeElectron: 'Electron 桌面应用',
  runtimeTauri: 'Tauri 2 桌面应用',
  errors: {
    shortName: '请输入简称。',
    realName: '请输入全名。',
    mobile: '请输入有效的手机号码。',
    email: '请输入有效的电子邮箱。',
  },
  toastAdded: '联系人已添加。',
  toastUpdated: '联系人已更新。',
  toastDeleted: '联系人已删除。',
};

const traditionalChinese: Messages = {
  appName: '聯絡人清單',
  appSubtitle: '將姓名、手機號碼與電子郵件集中保存。',
  contactsHeading: '聯絡人',
  contactsCount: (count) => `共 ${count} 位聯絡人`,
  addContact: '新增聯絡人',
  searchLabel: '搜尋聯絡人',
  searchPlaceholder: '依姓名、號碼或電子郵件搜尋',
  clearSearch: '清除搜尋',
  emptyTitle: '尚無聯絡人',
  emptyBody: '新增第一位聯絡人，將詳細資料集中保存於一處。',
  emptyAction: '新增第一位聯絡人',
  noResultsTitle: '找不到聯絡人',
  noResultsBody: '請嘗試其他關鍵字，或清除搜尋以查看所有聯絡人。',
  shortName: '簡稱',
  realName: '全名',
  mobile: '手機號碼',
  email: '電子郵件',
  shortNamePlaceholder: '例如：小明',
  realNamePlaceholder: '例如：陳小明',
  mobilePlaceholder: '例如：+886 912 345 678',
  emailPlaceholder: '例如：xiaoming@example.com',
  formTitleAdd: '新增聯絡人',
  formTitleEdit: '編輯聯絡人',
  formDescription: '所有欄位皆為必填。',
  save: '儲存聯絡人',
  saveChanges: '儲存變更',
  cancel: '取消',
  edit: '編輯',
  delete: '刪除',
  close: '關閉',
  editAria: (name) => `編輯聯絡人：${name}`,
  deleteAria: (name) => `刪除聯絡人：${name}`,
  deleteTitle: '要刪除這位聯絡人嗎？',
  deleteBody: '此操作會從本裝置的清單中移除該聯絡人，且無法復原。',
  deleteConfirm: '刪除聯絡人',
  savedOnDevice: '資料僅儲存在此裝置上，不會儲存到共用伺服器。',
  languageLabel: '語言',
  runtimeWeb: '網頁應用',
  runtimeElectron: 'Electron 桌面應用',
  runtimeTauri: 'Tauri 2 桌面應用',
  errors: {
    shortName: '請輸入簡稱。',
    realName: '請輸入全名。',
    mobile: '請輸入手機號碼。',
    email: '請輸入有效的電子郵件。',
  },
  toastAdded: '已新增聯絡人。',
  toastUpdated: '已更新聯絡人。',
  toastDeleted: '已刪除聯絡人。',
};

export const messages: Record<Language, Messages> = {
  en: english,
  'zh-CN': simplifiedChinese,
  'zh-TW': traditionalChinese,
};

export const languageLocales: Record<Language, string> = {
  en: 'en',
  'zh-CN': 'zh-CN',
  'zh-TW': 'zh-TW',
};

export function isLanguage(value: string | null): value is Language {
  return value === 'en' || value === 'zh-CN' || value === 'zh-TW';
}

export function detectLanguage(
  savedLanguage?: string | null,
  browserLanguage?: string,
): Language {
  if (savedLanguage && isLanguage(savedLanguage)) {
    return savedLanguage;
  }

  // navigator.language is only unavailable in unusual embedded contexts.
  // Keep an explicit fallback so the initial render is deterministic.
  const preferred =
    browserLanguage ??
    (typeof navigator === 'undefined' ? 'en' : navigator.language || 'en');

  if (preferred.toLowerCase().startsWith('zh')) {
    return /hant|tw|hk|mo/i.test(preferred) ? 'zh-TW' : 'zh-CN';
  }

  return 'en';
}
