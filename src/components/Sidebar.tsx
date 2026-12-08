import { useState } from "react";
import {
  House,
  CalendarDays,
  NotebookPen,
  Search,
  Star,
  Archive,
  Settings,
  Users,
} from "lucide-react";

const menuItems = [
  { label: "Dashboard", icon: House },
  { label: "Calendar", icon: CalendarDays },
  { label: "New Entry", icon: NotebookPen },
  { label: "Search", icon: Search },
  { label: "Favourites", icon: Star },
  { label: "Archive", icon: Archive },
  { label: "Profiles", icon: Users },
  { label: "Settings", icon: Settings },
  { label: "All Entries", icon: NotebookPen },
];

type SidebarProps = {
  activePage: string;
  onPageChange: (page: string) => void;
};

function Sidebar({ activePage, onPageChange }: SidebarProps) {
  const [isCollapsed, setIsCollapsed] = useState(false);

  return (
    <aside className={isCollapsed ? "sidebar collapsed" : "sidebar"}>
      <div>
        {!isCollapsed && <h2>HomeHub Diary</h2>}

        <button onClick={() => setIsCollapsed(!isCollapsed)}>
          {isCollapsed ? "Expand" : "Collapse"}
        </button>
      </div>
      <nav>
        {menuItems.map((item) => {
          const Icon = item.icon;

          return (
            <div
              key={item.label}
              className={activePage === item.label ? "active" : ""}
              onClick={() => onPageChange(item.label)}
            >
              <Icon size={20} />
              {!isCollapsed && <span>{item.label}</span>}
            </div>
          );
        })}
      </nav>
    </aside>
  );
}

export default Sidebar;