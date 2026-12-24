import type { Messages } from '../i18n';
import type { Contact } from '../types';
import { MailIcon, PencilIcon, PhoneIcon, TrashIcon } from './Icons';

const AVATAR_BACKGROUNDS = [
  'linear-gradient(145deg, #0f766e, #115e59)',
  'linear-gradient(145deg, #b45309, #92400e)',
  'linear-gradient(145deg, #1d4ed8, #1e40af)',
  'linear-gradient(145deg, #be123c, #9f1239)',
  'linear-gradient(145deg, #6d28d9, #5b21b6)',
  'linear-gradient(145deg, #0369a1, #075985)',
];

function avatarBackground(id: string): string {
  let hash = 0;
  for (const character of id) {
    hash = (hash * 31 + character.codePointAt(0)!) | 0;
  }

  return AVATAR_BACKGROUNDS[Math.abs(hash) % AVATAR_BACKGROUNDS.length];
}

function getInitials(realName: string, shortName: string): string {
  const name = realName.trim() || shortName.trim();
  if (!name) {
    return '?';
  }

  if (/[\u3400-\u9fff]/u.test(name)) {
    return Array.from(name)[0] ?? '?';
  }

  const words = name.split(/\s+/).filter(Boolean);
  return words
    .slice(0, 2)
    .map((word) => Array.from(word)[0])
    .join('')
    .toUpperCase();
}

function telHref(mobile: string): string {
  return `tel:${mobile.replace(/[^\d+]/g, '')}`;
}

interface ContactCardProps {
  contact: Contact;
  messages: Messages;
  onEdit: (contact: Contact) => void;
  onDelete: (contact: Contact) => void;
}

export function ContactCard({
  contact,
  messages,
  onEdit,
  onDelete,
}: ContactCardProps) {
  return (
    <li className="contact-card">
      <div
        className="avatar"
        style={{ background: avatarBackground(contact.id) }}
        aria-hidden="true"
      >
        {getInitials(contact.realName, contact.shortName)}
      </div>

      <div className="contact-identity">
        <h3>{contact.realName}</h3>
        <span className="short-name">{contact.shortName}</span>
      </div>

      <div className="contact-actions">
        <button
          className="contact-action"
          type="button"
          aria-label={messages.editAria(contact.realName)}
          title={messages.edit}
          onClick={() => onEdit(contact)}
        >
          <PencilIcon size={15} />
          <span>{messages.edit}</span>
        </button>
        <button
          className="contact-action contact-action--danger"
          type="button"
          aria-label={messages.deleteAria(contact.realName)}
          title={messages.delete}
          onClick={() => onDelete(contact)}
        >
          <TrashIcon size={15} />
          <span>{messages.delete}</span>
        </button>
      </div>

      <dl className="contact-details">
        <div className="detail">
          <dt>
            <PhoneIcon size={14} />
            <span>{messages.mobile}</span>
          </dt>
          <dd>
            <a href={telHref(contact.mobile)}>{contact.mobile}</a>
          </dd>
        </div>
        <div className="detail">
          <dt>
            <MailIcon size={14} />
            <span>{messages.email}</span>
          </dt>
          <dd>
            <a href={`mailto:${contact.email}`}>{contact.email}</a>
          </dd>
        </div>
      </dl>
    </li>
  );
}
