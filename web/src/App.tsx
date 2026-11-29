import { Navigate, Route, Routes } from "react-router";
import { AppShell } from "./components/Shell";
import { SessionProvider } from "./lib/session";
import { ToastProvider } from "./lib/toast";
import { AutomodPage } from "./pages/Automod";
import { CaseDetailPage } from "./pages/CaseDetail";
import { CasesPage } from "./pages/Cases";
import { CommandsPage } from "./pages/Commands";
import { ConfigPage } from "./pages/Config";
import { CustomCommandsPage } from "./pages/CustomCommands";
import { DashboardPage } from "./pages/Dashboard";
import { LoginPage } from "./pages/Login";
import { ModulesPage } from "./pages/Modules";
import { NotesPage } from "./pages/Notes";
import { RanksPage } from "./pages/Ranks";
import { ReactionRolesPage } from "./pages/ReactionRoles";
import { SettingsPage } from "./pages/Settings";
import { WarningsPage } from "./pages/Warnings";

export default function App() {
  return (
    <SessionProvider>
      <ToastProvider>
        <Routes>
          <Route path="/login" element={<LoginPage />} />
          <Route element={<AppShell />}>
            <Route index element={<DashboardPage />} />
            <Route path="settings" element={<SettingsPage />} />
            <Route path="modules" element={<ModulesPage />} />
            <Route path="modules/automod" element={<AutomodPage />} />
            <Route path="commands" element={<CommandsPage />} />
            <Route path="config" element={<ConfigPage />} />
            <Route path="cases" element={<CasesPage />} />
            <Route path="cases/:caseNo" element={<CaseDetailPage />} />
            <Route path="warnings" element={<WarningsPage />} />
            <Route path="notes" element={<NotesPage />} />
            <Route path="custom-commands" element={<CustomCommandsPage />} />
            <Route path="ranks" element={<RanksPage />} />
            <Route path="reaction-roles" element={<ReactionRolesPage />} />
          </Route>
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </ToastProvider>
    </SessionProvider>
  );
}
