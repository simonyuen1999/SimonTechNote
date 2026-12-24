import {
  useState,
  type ChangeEvent,
  type FormEvent,
} from 'react';
import type { Messages } from '../i18n';
import type { Contact, ContactDraft } from '../types';
import { CloseIcon } from './Icons';
import { Modal } from './Modal';

interface ContactFormProps {
  contact: Contact | null;
  messages: Messages;
  onCancel: () => void;
  onSave: (draft: ContactDraft) => void;
}

type FormErrors = Partial<Record<keyof ContactDraft, string>>;

const MOBILE_PATTERN = /^\+?[\d\s().-]+$/;
const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

function Field({
  id,
  label,
  value,
  placeholder,
  type = 'text',
  autoComplete,
  inputMode,
  maxLength,
  error,
  fullWidth = false,
  autoFocus = false,
  onChange,
}: {
  id: string;
  label: string;
  value: string;
  placeholder: string;
  type?: string;
  autoComplete: string;
  inputMode?: 'tel' | 'email' | 'text';
  maxLength: number;
  error?: string;
  fullWidth?: boolean;
  autoFocus?: boolean;
  onChange: (event: ChangeEvent<HTMLInputElement>) => void;
}) {
  const errorId = `${id}-error`;

  return (
    <div className={fullWidth ? 'form-field form-field--full' : 'form-field'}>
      <label htmlFor={id}>{label}</label>
      <input
        id={id}
        name={id}
        type={type}
        value={value}
        placeholder={placeholder}
        autoComplete={autoComplete}
        inputMode={inputMode}
        maxLength={maxLength}
        autoFocus={autoFocus}
        aria-invalid={Boolean(error)}
        aria-describedby={error ? errorId : undefined}
        onChange={onChange}
      />
      {error ? (
        <span className="field-error" id={errorId}>
          {error}
        </span>
      ) : null}
    </div>
  );
}

export function ContactForm({
  contact,
  messages,
  onCancel,
  onSave,
}: ContactFormProps) {
  const [values, setValues] = useState<ContactDraft>(() =>
    contact
      ? {
          shortName: contact.shortName,
          realName: contact.realName,
          mobile: contact.mobile,
          email: contact.email,
        }
      : {
          shortName: '',
          realName: '',
          mobile: '',
          email: '',
        },
  );
  const [errors, setErrors] = useState<FormErrors>({});

  const handleChange = (field: keyof ContactDraft, event: ChangeEvent<HTMLInputElement>) => {
    const { value } = event.target;
    setValues((current) => ({ ...current, [field]: value }));

    if (errors[field]) {
      setErrors((current) => ({ ...current, [field]: undefined }));
    }
  };

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();

    const draft: ContactDraft = {
      shortName: values.shortName.trim(),
      realName: values.realName.trim().replace(/\s+/g, ' '),
      mobile: values.mobile.trim(),
      email: values.email.trim(),
    };

    const nextErrors: FormErrors = {};
    if (!draft.shortName) {
      nextErrors.shortName = messages.errors.shortName;
    }
    if (!draft.realName) {
      nextErrors.realName = messages.errors.realName;
    }

    const digits = draft.mobile.replace(/\D/g, '');
    if (
      !draft.mobile ||
      !MOBILE_PATTERN.test(draft.mobile) ||
      digits.length < 6 ||
      digits.length > 15
    ) {
      nextErrors.mobile = messages.errors.mobile;
    }

    if (!EMAIL_PATTERN.test(draft.email)) {
      nextErrors.email = messages.errors.email;
    }

    if (Object.keys(nextErrors).length > 0) {
      setErrors(nextErrors);
      return;
    }

    onSave(draft);
  };

  return (
    <Modal
      labelledBy="contact-form-title"
      describedBy="contact-form-description"
      onClose={onCancel}
    >
      <form className="modal-form" onSubmit={handleSubmit} noValidate>
        <div className="modal-header">
          <div>
            <h2 id="contact-form-title">
              {contact ? messages.formTitleEdit : messages.formTitleAdd}
            </h2>
            <p id="contact-form-description">{messages.formDescription}</p>
          </div>
          <button
            className="icon-button"
            type="button"
            aria-label={messages.close}
            title={messages.close}
            onClick={onCancel}
          >
            <CloseIcon size={20} />
          </button>
        </div>

        <div className="form-grid">
          <Field
            id="shortName"
            label={messages.shortName}
            value={values.shortName}
            placeholder={messages.shortNamePlaceholder}
            autoComplete="nickname"
            maxLength={50}
            error={errors.shortName}
            autoFocus
            onChange={(event) => handleChange('shortName', event)}
          />
          <Field
            id="realName"
            label={messages.realName}
            value={values.realName}
            placeholder={messages.realNamePlaceholder}
            autoComplete="name"
            maxLength={100}
            error={errors.realName}
            onChange={(event) => handleChange('realName', event)}
          />
          <Field
            id="mobile"
            label={messages.mobile}
            value={values.mobile}
            placeholder={messages.mobilePlaceholder}
            type="tel"
            inputMode="tel"
            autoComplete="tel"
            maxLength={32}
            error={errors.mobile}
            fullWidth
            onChange={(event) => handleChange('mobile', event)}
          />
          <Field
            id="email"
            label={messages.email}
            value={values.email}
            placeholder={messages.emailPlaceholder}
            type="email"
            inputMode="email"
            autoComplete="email"
            maxLength={254}
            error={errors.email}
            fullWidth
            onChange={(event) => handleChange('email', event)}
          />
        </div>

        <div className="modal-actions">
          <button className="button secondary" type="button" onClick={onCancel}>
            {messages.cancel}
          </button>
          <button className="button primary" type="submit">
            {contact ? messages.saveChanges : messages.save}
          </button>
        </div>
      </form>
    </Modal>
  );
}
