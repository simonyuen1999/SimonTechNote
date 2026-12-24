import {
  useEffect,
  useMemo,
  useState,
  type ChangeEvent,
} from 'react';
import { ConfirmDialog } from './components/ConfirmDialog';
import { ContactCard } from './components/ContactCard';
import { ContactForm } from './components/ContactForm';
import {
  CheckIcon,
  ChevronDownIcon,
  DeviceIcon,
  GlobeIcon,
  PlusIcon,
  SearchIcon,
  UsersIcon,
  CloseIcon,
} from './components/Icons';
import {
  detectLanguage,
  isLanguage,
  LANGUAGE_STORAGE_KEY,
  languageLocales,
  languageOptions,
  messages as translations,
  type Language,
} from './i18n';
import { getRuntime } from './runtime';
import { createContactId, loadContacts, saveContacts } from './storage';
import type { Contact, ContactDraft, ToastKey } from './types';

function initialLanguage(): Language {
  if (typeof window === 'undefined') {
    return 'en';
  }

  let saved: string | null = null;
  try {
    saved = window.localStorage.getItem(LANGUAGE_STORAGE_KEY);
  } catch {
    // Ignore storage access errors and fall back to the browser language.
  }

  return detectLanguage(saved);
}

interface ToastState {
  key: ToastKey;
}

export default function App() {
  const [language, setLanguage] = useState<Language>(initialLanguage);
  const [contacts, setContacts] = useState<Contact[]>(loadContacts);
  const [search, setSearch] = useState('');
  const [formOpen, setFormOpen] = useState(false);
  const [editingContact, setEditingContact] = useState<Contact | null>(null);
  const [deletingContact, setDeletingContact] = useState<Contact | null>(null);
  const [toast, setToast] = useState<ToastState | null>(null);

  const t = translations[language];
  const locale = languageLocales[language];
  const runtime = getRuntime();

  useEffect(() => {
    saveContacts(contacts);
  }, [contacts]);

  useEffect(() => {
    document.documentElement.lang = language;
    document.title = t.appName;

    try {
      window.localStorage.setItem(LANGUAGE_STORAGE_KEY, language);
    } catch {
      // The language still works for this session if storage is unavailable.
    }
  }, [language, t.appName]);

  useEffect(() => {
    if (!toast) {
      return;
    }

    const timer = window.setTimeout(() => {
      setToast(null);
    }, 2800);

    return () => window.clearTimeout(timer);
  }, [toast]);

  const collator = useMemo(
    () => new Intl.Collator(locale, { sensitivity: 'base', numeric: true }),
    [locale],
  );

  const visibleContacts = useMemo(() => {
    const query = search.trim().toLocaleLowerCase(locale);
    const digitQuery = query.replace(/\D/g, '');

    const matches = contacts.filter((contact) => {
      if (!query) {
        return true;
      }

      const searchable = [
        contact.shortName,
        contact.realName,
        contact.mobile,
        contact.email,
      ]
        .join(' ')
        .toLocaleLowerCase(locale);

      if (searchable.includes(query)) {
        return true;
      }

      return (
        digitQuery.length >= 3 &&
        contact.mobile.replace(/\D/g, '').includes(digitQuery)
      );
    });

    return matches.sort(
      (first, second) =>
        collator.compare(first.realName, second.realName) ||
        collator.compare(first.shortName, second.shortName),
    );
  }, [contacts, search, locale, collator]);

  const runtimeLabel =
    runtime === 'electron'
      ? t.runtimeElectron
      : runtime === 'tauri'
        ? t.runtimeTauri
        : t.runtimeWeb;

  const openCreateForm = () => {
    setEditingContact(null);
    setFormOpen(true);
  };

  const openEditForm = (contact: Contact) => {
    setEditingContact(contact);
    setFormOpen(true);
  };

  const closeForm = () => {
    setFormOpen(false);
    setEditingContact(null);
  };

  const showToast = (key: ToastKey) => {
    setToast({ key });
  };

  const handleSave = (draft: ContactDraft) => {
    const now = new Date().toISOString();

    if (editingContact) {
      setContacts((current) =>
        current.map((contact) =>
          contact.id === editingContact.id
            ? { ...contact, ...draft, updatedAt: now }
            : contact,
        ),
      );
      showToast('toastUpdated');
    } else {
      const newContact: Contact = {
        id: createContactId(),
        ...draft,
        createdAt: now,
        updatedAt: now,
      };
      setContacts((current) => [...current, newContact]);
      showToast('toastAdded');
    }

    closeForm();
  };

  const handleDelete = () => {
    if (!deletingContact) {
      return;
    }

    setContacts((current) =>
      current.filter((contact) => contact.id !== deletingContact.id),
    );
    setDeletingContact(null);
    showToast('toastDeleted');
  };

  const handleLanguageChange = (event: ChangeEvent<HTMLSelectElement>) => {
    if (isLanguage(event.target.value)) {
      setLanguage(event.target.value);
    }
  };

  return (
    <div className="app">
      <header className="app-header">
        <div className="brand">
          <div className="brand-mark" aria-hidden="true">
            <UsersIcon size={27} />
          </div>
          <div>
            <h1>{t.appName}</h1>
            <p>{t.appSubtitle}</p>
          </div>
        </div>

        <div className="header-tools">
          <span className="runtime-chip" data-runtime={runtime}>
            <span className="runtime-dot" aria-hidden="true" />
            {runtimeLabel}
          </span>

          <div className="language-picker">
            <GlobeIcon size={16} className="language-icon" />
            <select
              value={language}
              aria-label={t.languageLabel}
              onChange={handleLanguageChange}
            >
              {languageOptions.map((option) => (
                <option key={option.code} value={option.code}>
                  {option.label}
                </option>
              ))}
            </select>
            <ChevronDownIcon size={15} className="language-chevron" />
          </div>
        </div>
      </header>

      <main className="app-main">
        <section className="toolbar">
          <div className="list-heading">
            <h2>{t.contactsHeading}</h2>
            <span className="count-pill">
              {t.contactsCount(visibleContacts.length)}
            </span>
          </div>

          <div className="toolbar-actions">
            {contacts.length > 0 ? (
              <div className="search-box">
                <SearchIcon size={18} className="search-icon" />
                <input
                  type="search"
                  value={search}
                  placeholder={t.searchPlaceholder}
                  aria-label={t.searchLabel}
                  onChange={(event) => setSearch(event.target.value)}
                />
                {search ? (
                  <button
                    className="search-clear"
                    type="button"
                    aria-label={t.clearSearch}
                    title={t.clearSearch}
                    onClick={() => setSearch('')}
                  >
                    <CloseIcon size={15} />
                  </button>
                ) : null}
              </div>
            ) : null}

            <button className="button primary" type="button" onClick={openCreateForm}>
              <PlusIcon size={18} />
              <span>{t.addContact}</span>
            </button>
          </div>
        </section>

        {contacts.length === 0 ? (
          <section className="empty-state">
            <div className="empty-art" aria-hidden="true">
              <UsersIcon size={42} />
            </div>
            <h3>{t.emptyTitle}</h3>
            <p>{t.emptyBody}</p>
            <button
              className="button primary"
              type="button"
              onClick={openCreateForm}
            >
              <PlusIcon size={18} />
              <span>{t.emptyAction}</span>
            </button>
          </section>
        ) : visibleContacts.length === 0 ? (
          <section className="empty-state empty-state--search">
            <div className="empty-art empty-art--small" aria-hidden="true">
              <SearchIcon size={34} />
            </div>
            <h3>{t.noResultsTitle}</h3>
            <p>{t.noResultsBody}</p>
            <button
              className="button secondary"
              type="button"
              onClick={() => setSearch('')}
            >
              {t.clearSearch}
            </button>
          </section>
        ) : (
          <ul className="contact-list">
            {visibleContacts.map((contact) => (
              <ContactCard
                key={contact.id}
                contact={contact}
                messages={t}
                onEdit={openEditForm}
                onDelete={setDeletingContact}
              />
            ))}
          </ul>
        )}
      </main>

      <footer className="app-footer">
        <span>
          <DeviceIcon size={15} />
          {t.savedOnDevice}
        </span>
      </footer>

      {formOpen ? (
        <ContactForm
          contact={editingContact}
          messages={t}
          onCancel={closeForm}
          onSave={handleSave}
        />
      ) : null}

      {deletingContact ? (
        <ConfirmDialog
          contact={deletingContact}
          messages={t}
          onCancel={() => setDeletingContact(null)}
          onConfirm={handleDelete}
        />
      ) : null}

      {toast ? (
        <div className="toast" role="status">
          <CheckIcon size={17} />
          <span>{t[toast.key]}</span>
        </div>
      ) : null}
    </div>
  );
}
