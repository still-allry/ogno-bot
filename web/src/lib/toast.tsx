import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { gsap, useGSAP, reducedMotion } from "./gsap";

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

export function ToastProvider({ children }: { children: ReactNode }) {
  const [toast, setToast] = useState<Toast | null>(null);

  const notify = useCallback<Notify>((message, kind = "ok") => {
    setToast({ id: Date.now(), message, kind });
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), 4200);
    return () => window.clearTimeout(timer);
  }, [toast]);

  return (
    <ToastContext.Provider value={notify}>
      {children}
      {toast && <ToastView key={toast.id} toast={toast} />}
    </ToastContext.Provider>
  );
}

function ToastView({ toast }: { toast: Toast }) {
  const ref = useRef<HTMLDivElement>(null);

  useGSAP(
    () => {
      if (!ref.current || reducedMotion()) return;
      gsap.fromTo(
        ref.current,
        { y: -14, opacity: 0, scale: 0.97 },
        { y: 0, opacity: 1, scale: 1, duration: 0.45, ease: "back.out(1.6)" },
      );
    },
    { scope: ref },
  );

  const tone = toast.kind === "error" ? "border-danger/40 text-danger" : "border-accent/40 text-accent";
  return (
    <div
      ref={ref}
      role="status"
      aria-live="polite"
      className={`fixed top-5 right-5 z-50 max-w-sm rounded-2xl border bg-paper-2 px-4 py-3 text-sm shadow-2xl ${tone}`}
    >
      {toast.message}
    </div>
  );
}
