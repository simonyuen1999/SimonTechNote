import type { Messages } from '../i18n';
import type { Contact } from '../types';
import { TrashIcon } from './Icons';
import { Modal } from './Modal';

interface ConfirmDialogProps {
  contact: Contact;
  messages: Messages;
  onCancel: () => void;
  onConfirm: () => void;
}

export function ConfirmDialog({
  contact,
  messages,
  onCancel,
  onConfirm,
}: ConfirmDialogProps) {
  return (
    <Modal
      className="modal--confirm"
      labelledBy="delete-dialog-title"
      describedBy="delete-dialog-description"
      onClose={onCancel}
    >
      <div className="confirm-content">
        <div className="confirm-icon" aria-hidden="true">
          <TrashIcon size={24} />
        </div>
        <h2 id="delete-dialog-title">{messages.deleteTitle}</h2>
        <p id="delete-dialog-description">{messages.deleteBody}</p>

        <div className="confirm-target">
          <span className="confirm-target__name">{contact.realName}</span>
          <span className="confirm-target__short">{contact.shortName}</span>
        </div>

        <div className="modal-actions">
          <button
            className="button secondary"
            type="button"
            autoFocus
            onClick={onCancel}
          >
            {messages.cancel}
          </button>
          <button className="button danger" type="button" onClick={onConfirm}>
            {messages.deleteConfirm}
          </button>
        </div>
      </div>
    </Modal>
  );
}
