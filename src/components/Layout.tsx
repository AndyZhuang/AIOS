import { Outlet, NavLink } from 'react-router-dom';
import { LayoutDashboard, Bot, MessageSquare, Settings, ChevronLeft, ChevronRight } from 'lucide-react';
import { useState, KeyboardEvent } from 'react';
import './Layout.css';

const navItems = [
  { path: '/dashboard', icon: LayoutDashboard, label: 'Dashboard' },
  { path: '/agents', icon: Bot, label: 'Agents' },
  { path: '/chat', icon: MessageSquare, label: 'Chat' },
  { path: '/settings', icon: Settings, label: 'Settings' },
];

export function Layout() {
  const [collapsed, setCollapsed] = useState(false);

  const handleKeyDown = (e: KeyboardEvent<HTMLAnchorElement>, index: number) => {
    let newIndex = index;

    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault();
        newIndex = (index + 1) % navItems.length;
        break;
      case 'ArrowUp':
        e.preventDefault();
        newIndex = (index - 1 + navItems.length) % navItems.length;
        break;
      case 'Home':
        e.preventDefault();
        newIndex = 0;
        break;
      case 'End':
        e.preventDefault();
        newIndex = navItems.length - 1;
        break;
      default:
        return;
    }

    const navLinks = document.querySelectorAll('.nav-item');
    (navLinks[newIndex] as HTMLElement)?.focus();
  };
  
  return (
    <div className="layout" role="application" aria-label="Agent OS Application">
      <aside 
        className={`sidebar ${collapsed ? 'collapsed' : ''}`}
        role="navigation"
        aria-label="Main navigation"
      >
        <div className="sidebar-header">
          <div className="logo" role="banner">
            {!collapsed && <span className="logo-text">AgentOS</span>}
            {collapsed && <span className="logo-icon" aria-label="AgentOS">A</span>}
          </div>
          <button
            className="collapse-btn"
            onClick={() => setCollapsed(!collapsed)}
            aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
            aria-expanded={!collapsed}
          >
            {collapsed ? <ChevronRight size={16} /> : <ChevronLeft size={16} />}
          </button>
        </div>
        
        <nav className="sidebar-nav" role="navigation" aria-label="Primary">
          {navItems.map((item, index) => (
            <NavLink
              key={item.path}
              to={item.path}
              className={({ isActive }) => `nav-item ${isActive ? 'active' : ''}`}
              aria-label={item.label}
              tabIndex={0}
              onKeyDown={(e) => handleKeyDown(e, index)}
            >
              <item.icon size={20} aria-hidden="true" />
              {!collapsed && <span>{item.label}</span>}
            </NavLink>
          ))}
        </nav>
        
        <div className="sidebar-footer" role="contentinfo">
          {!collapsed && (
            <div className="status-indicator" aria-live="polite">
              <span className="status-dot offline" aria-hidden="true"></span>
              <span>Offline</span>
            </div>
          )}
        </div>
      </aside>
      
      <main className="main-content" role="main" tabIndex={-1} aria-label="Main content">
        <Outlet />
      </main>
    </div>
  );
}
