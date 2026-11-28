import React from "react";
import { RouterProvider, createBrowserRouter, Outlet } from "react-router-dom";
import { AppSidebar } from "./components/AppSidebar";
import { FeaturesPage } from "./pages/FeaturesPage";
import { AccountsPage } from "./pages/AccountsPage";
import { OverviewPage } from "./pages/OverviewPage";

export const router = createBrowserRouter([
  {
    path: "/",
    element: (
      <div style={{ minHeight: "100vh", backgroundColor: "#0B0D14", color: "#F8FAFC" }}>
        <AppSidebar />
        <main style={{ marginLeft: "256px", padding: "24px 48px" }}>
          <Outlet />
        </main>
      </div>
    ),
    children: [
      { index: true, element: <OverviewPage /> },
      { path: "features", element: <FeaturesPage /> },
      { path: "accounts", element: <AccountsPage /> },
      { path: "overview", element: <OverviewPage /> },
      { path: "my-files", element: <FilesPage /> },
      { path: "cloud-accounts", element: <CloudAccountsPage /> },
      { path: "transfers", element: <TransfersPage /> },
      { path: "synchronization", element: <SyncPage /> },
      { path: "backups", element: <BackupsPage /> },
      { path: "devices", element: <DevicesPage /> },
      { path: "virtual-drive", element: <VirtualDrivePage /> },
      { path: "analytics", element: <AnalyticsPage /> },
      { path: "team-members", element: <TeamPage /> },
      { path: "settings", element: <SettingsPage /> }
    ]
  }
]);

// Import remaining page components
import { FilesPage } from "./pages/FilesPage";
import { CloudAccountsPage } from "./pages/CloudAccountsPage";
import { TransfersPage } from "./pages/TransfersPage";
import { SyncPage } from "./pages/SyncPage";
import { BackupsPage } from "./pages/BackupsPage";
import { DevicesPage } from "./pages/DevicesPage";
import { VirtualDrivePage } from "./pages/VirtualDrivePage";
import { AnalyticsPage } from "./pages/AnalyticsPage";
import { TeamPage } from "./pages/TeamPage";
import { SettingsPage } from "./pages/SettingsPage";

export default function App() {
  return <RouterProvider router={router} />;
}
