import { createContext, useContext, useEffect, useState, type ReactNode } from "react";
import { api, setCsrf } from "./api";
import type { Me } from "./types";

type SessionState = { status: "loading" } | { status: "anon" } | { status: "ready"; me: Me };

const SessionContext = createContext<SessionState>({ status: "loading" });

/** Loads /api/me once. A 401 (or any failure) leaves the user signed out. */
export function SessionProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<SessionState>({ status: "loading" });

  useEffect(() => {
    api
      .get<Me>("/api/me")
      .then((me) => {
        setCsrf(me.csrf);
        setState({ status: "ready", me });
      })
      .catch(() => setState({ status: "anon" }));
  }, []);

  return <SessionContext.Provider value={state}>{children}</SessionContext.Provider>;
}

export function useSession(): SessionState {
  return useContext(SessionContext);
}
