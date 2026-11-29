import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";

type Kind = "ok" | "error";
interface Toast {
  id: number;
  message: string;
  kind: Kind;
}

type Notify = (message: string, kind?: Kind) => void;
const ToastContext = createContext<Notify>(() => {});

export function useNotify(): Notify {
  return useContext(ToastContext);
}

const VISIBLE_MS = 4200;

export function ToastProvider({ children }: { children: ReactNode }) {
  const [toast, setToast] = useState<Toast | null>(null);
  const [closing, setClosing] = useState(false);

  const notify = useCallback<Notify>((message, kind = "ok") => {
    setClosing(false);
    setToast({ id: Date.now(), message, kind });
  }, []);

  useEffect(() => {
    if (!toast || closing) return;
    const timer = window.setTimeout(() => setClosing(true), VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [toast, closing]);

  return (
    <ToastContext.Provider value={notify}>
      {children}
      {toast && (
        <ToastView
          key={toast.id}
          toast={toast}
          closing={closing}
          onExited={() => {
            setToast(null);
            setClosing(false);
          }}
        />
      )}
    </ToastContext.Provider>
  );
}

/**
 * Toast. The entrance and the exit share one CSS transition, so the message
 * arrives and leaves along the same path instead of popping into place.
 */
function ToastView({ toast, closing, onExited }: { toast: Toast; closing: boolean; onExited: () => void }) {
  const done = useRef(false);

  function finish() {
    if (done.current) return;
    done.current = true;
    onExited();
  }

  // Fallback: if the transition never runs (hidden tab), the toast still leaves.
  useEffect(() => {
    if (!closing) return;
    const timer = window.setTimeout(finish, 500);
    return () => window.clearTimeout(timer);
  }, [closing]);

  const tone = toast.kind === "error" ? "border-danger/40 text-danger" : "border-accent/40 text-accent";
  return (
    <div
      role="status"
      aria-live="polite"
      data-closing={closing ? "" : undefined}
      onTransitionEnd={(event) => {
        if (event.propertyName === "opacity") finish();
      }}
      className={`toast fixed top-20 left-4 right-4 z-50 rounded-[var(--radius-control)] border bg-paper-2 px-4 py-3 text-sm shadow-[var(--shadow-overlay)] sm:left-auto sm:right-5 sm:max-w-sm ${tone}`}
    >
      {toast.message}
    </div>
  );
}
