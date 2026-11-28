
import React from "react";
import { NavLink } from "react-router-dom";
import {
  Home,
  Folder,
  Cloud,
  Upload,
  RefreshCw,
  HardDrive,
  Cpu,
  MonitorIcon as MonitorLine,
  BarChart3,
  Users,
  Settings,
} from "lucide-react";

const items = [
  { label: "Overview", path: "/overview", icon: Home },
  { label: "My Files", path: "/my-files", icon: Folder },
  { label: "Cloud Accounts", path: "/cloud-accounts", icon: Cloud },
  { label: "Transfers", path: "/transfers", icon: Upload },
  { label: "Synchronization", path: "/synchronization", icon: RefreshCw },
  { label: "Backups", path: "/backups", icon: HardDrive },
  { label: "Devices", path: "/devices", icon: Cpu },
  { label: "Virtual Drive", path: "/virtual-drive", icon: MonitorLine },
  { label: "Analytics", path: "/analytics", icon: BarChart3 },
  { label: "Team & Members", path: "/team-members", icon: Users },
  { label: "Settings", path: "/settings", icon: Settings },
];

export function AppSidebar() {
  return (
    <aside
      style={{
        width: "256px",
        position: "fixed",
        left: 0,
        top: 0,
        bottom: 0,
        backgroundColor: "#111521",
        borderRight: "1px solid #252C3D",
        padding: 0,
        zIndex: 100,
      }}
    >
      <div
        style={{
          padding: "24px",
          borderBottom: "1px solid #252C3D",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: "12px" }}>
          <div
            style={{
              width: "40px",
              height: "40px",
              background: "linear-gradient(135deg, #635BFF, #3B82F6)",
              borderRadius: "10px",
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
            }}
          >
            <Cloud size={24} color="#fff" />
          </div>
          <span
            style={{
              fontSize: "20px",
              fontWeight: "bold",
              color: "#F8FAFC",
            }}
          >
            CloudFusion
          </span>
        </div>
      </div>

      <nav style={{ padding: "16px" }}>
        {items.map(({ label, path, icon: Icon }) => (
          <NavLink
            key={path}
            to={path}
            end
            style={({ isActive }) => ({
              display: "flex",
              alignItems: "center",
              gap: "12px",
              padding: "12px 16px",
              borderRadius: "10px",
              textDecoration: "none",
              color: isActive ? "#FFFFFF" : "#94A3B8",
              fontWeight: isActive ? 600 : 500,
              backgroundColor: isActive ? "#635BFF" : "transparent",
              border: isActive
                ? "1px solid #817BFF"
                : "1px solid transparent",
              marginBottom: "4px",
              cursor: "pointer",
              transition: "all 180ms ease",
              boxShadow: isActive
                ? "0 4px 14px rgba(99, 91, 255, 0.20)"
                : "none",
            })}
            onMouseEnter={(e) => {
              if (e.currentTarget.getAttribute("aria-current") !== "page") {
                e.currentTarget.style.backgroundColor = "#1D2435";
                e.currentTarget.style.color = "#FFFFFF";
              }
            }}
            onMouseLeave={(e) => {
              if (e.currentTarget.getAttribute("aria-current") !== "page") {
                e.currentTarget.style.backgroundColor = "transparent";
                e.currentTarget.style.color = "#94A3B8";
              }
            }}
          >
            <Icon size={19} />
            <span>{label}</span>
          </NavLink>
        ))}
      </nav>
    </aside>
  );
}
