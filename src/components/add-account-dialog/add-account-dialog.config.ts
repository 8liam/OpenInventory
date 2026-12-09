import { AUTH_STATUS } from "~/lib/storage/storage.config";

export const ADD_ACCOUNT_DIALOG = {
  dialogClass:
    "m-auto w-[min(92vw,26rem)] rounded-lg border border-border-strong bg-card p-0 text-foreground backdrop:bg-black/60",
  bodyClass: "flex flex-col gap-4 p-6",
  cancelClass: "self-end",
  /** Login states the server must be told to drop when the dialog is dismissed. */
  cancellableStatuses: [AUTH_STATUS.qrPending, AUTH_STATUS.connecting, AUTH_STATUS.error],
} as const;
