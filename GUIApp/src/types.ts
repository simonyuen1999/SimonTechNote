export interface Contact {
  id: string;
  shortName: string;
  realName: string;
  mobile: string;
  email: string;
  createdAt: string;
  updatedAt: string;
}

export type ContactDraft = Pick<
  Contact,
  'shortName' | 'realName' | 'mobile' | 'email'
>;

export type ToastKey = 'toastAdded' | 'toastUpdated' | 'toastDeleted';
