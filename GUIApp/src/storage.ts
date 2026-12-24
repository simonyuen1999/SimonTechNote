import type { Contact } from './types';

const CONTACTS_STORAGE_KEY = 'simon-contact-list.contacts.v1';

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null;

const isStoredContact = (value: unknown): value is Contact => {
  if (!isRecord(value)) {
    return false;
  }

  return (
    typeof value.id === 'string' &&
    typeof value.shortName === 'string' &&
    typeof value.realName === 'string' &&
    typeof value.mobile === 'string' &&
    typeof value.email === 'string' &&
    typeof value.createdAt === 'string' &&
    typeof value.updatedAt === 'string'
  );
};

export function loadContacts(): Contact[] {
  try {
    const raw = window.localStorage.getItem(CONTACTS_STORAGE_KEY);
    if (!raw) {
      return [];
    }

    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter(isStoredContact) : [];
  } catch {
    // Corrupt or unavailable storage should not prevent the app from opening.
    return [];
  }
}

export function saveContacts(contacts: Contact[]): void {
  try {
    window.localStorage.setItem(CONTACTS_STORAGE_KEY, JSON.stringify(contacts));
  } catch {
    // Storage can be unavailable in private or locked-down contexts.
  }
}

export function createContactId(): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) {
    return crypto.randomUUID();
  }

  return `contact-${Date.now()}-${Math.random().toString(36).slice(2)}`;
}
