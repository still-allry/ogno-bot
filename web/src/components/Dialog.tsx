import { useEffect, useId, useRef, type ReactNode } from "react";

interface DialogProps {
  open: boolean;
  title: string;
  description?: string;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
}

/**
 * Modal dialog on the native element. The browser handles the top layer, focus
 * containment, Escape and the backdrop, so this only wires React state to it.
 *
 * The sheet animates out before it closes. The element stays in the top layer
 * while the fade runs, then `close()` hands the page back to the browser.
 */
export function Dialog({ open, title, description, onClose, children, footer }: DialogProps) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  const closeRef = useRef(onClose);
  closeRef.current = onClose;
  const closingRef = useRef(false);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (open && !el.open) {
      el.showModal();
      // The browser focuses the close button by default. A dialog that edits
      // something should start on its first field instead.
      el.querySelector<HTMLElement>("[data-autofocus]")?.focus();
    }
    // A programmatic close takes the same exit path as a click, so the sheet
    // never snaps away after a save.
    if (!open && el.open) requestClose();
  }, [open]);

  /** Fades the sheet out, then closes it. The native close event reports back. */
  function requestClose() {
    const el = ref.current;
    if (!el || closingRef.current || !el.open) return;
    closingRef.current = true;
    el.setAttribute("data-closing", "");

    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      window.clearTimeout(timer);
      el.removeEventListener("transitionend", onTransitionEnd);
      el.removeAttribute("data-closing");
      el.close();
    };
    const onTransitionEnd = (event: TransitionEvent) => {
      if (event.target !== el || event.propertyName !== "opacity") return;
      finish();
    };
    // Fallback: if the transition never runs, the dialog still closes.
    const timer = window.setTimeout(finish, 500);
    el.addEventListener("transitionend", onTransitionEnd);
  }

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    // Native "close" event: Escape, the close button, or a light dismiss.
    const handleClose = () => closeRef.current();
    // Escape asks first, so the sheet can leave on its own path.
    const handleCancel = (event: Event) => {
      event.preventDefault();
      requestClose();
    };
    el.addEventListener("close", handleClose);
    el.addEventListener("cancel", handleCancel);
    return () => {
      // Only detach. Closing here would fire the close event during React's
      // StrictMode double mount and close the dialog right after it opens.
      // Removing the element from the document already releases the top layer.
      el.removeEventListener("close", handleClose);
      el.removeEventListener("cancel", handleCancel);
    };
  }, []);

  return (
    <dialog
      ref={ref}
      aria-labelledby={titleId}
      onClick={(event) => {
        // Light dismiss: a click on the backdrop lands on the dialog itself.
        if (event.target === ref.current) requestClose();
      }}
      className="md-dialog m-auto w-[min(46rem,calc(100vw-2rem))] max-h-[90vh] overflow-hidden p-0 text-ink shadow-[var(--shadow-overlay)]"
    >
      <div className="flex max-h-[90vh] flex-col">
        <div className="flex items-start justify-between gap-4 border-b border-rule px-5 py-4">
          <div className="min-w-0">
            <h2 id={titleId} className="font-display text-lg font-bold text-ink">
              {title}
            </h2>
            {description && <p className="mt-1 text-sm text-ink-muted">{description}</p>}
          </div>
          <button
            type="button"
            onClick={requestClose}
            aria-label="Close dialog"
            className="pressable -mr-1 grid h-11 w-11 shrink-0 place-items-center rounded-full border border-transparent text-ink-dim hover:border-rule hover:text-ink"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8} className="h-4 w-4" aria-hidden>
              <path d="M6 6l12 12M18 6L6 18" />
            </svg>
          </button>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-5">{children}</div>
        {footer && <div className="flex flex-wrap items-center justify-end gap-2 border-t border-rule px-5 py-4">{footer}</div>}
      </div>
    </dialog>
  );
}
