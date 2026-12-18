import { ROUTES, useNavigationStore } from '../state/navigation/navigationStore';
import { cx, Icon, IconButton, Tooltip } from '../ui';
import markDark from '../../assets/logos/pagehog-mark-dark.svg';
import markLight from '../../assets/logos/pagehog-mark-light.svg';

interface SidebarProps {
  collapsed: boolean;
  onToggle: () => void;
}

export function Sidebar({ collapsed, onToggle }: SidebarProps) {
  const route = useNavigationStore((state) => state.route);
  const navigate = useNavigationStore((state) => state.navigate);
  const main = ROUTES.filter((item) => item.id !== 'settings');
  const settings = ROUTES.find((item) => item.id === 'settings');

  const item = (info: (typeof ROUTES)[number]) => (
    <Tooltip key={info.id} label={info.label}>
      <button
        type="button"
        className={cx('nav-item', route === info.id && 'nav-item-active')}
        aria-current={route === info.id ? 'page' : undefined}
        aria-label={info.label}
        onClick={() => navigate(info.id)}
      >
        <Icon name={info.icon} />
        <span className="nav-label">{info.label}</span>
      </button>
    </Tooltip>
  );

  return (
    <aside className="sidebar glass" data-collapsed={collapsed} aria-label="Primary">
      <div className="brand">
        <img className="mark mark-on-dark" src={markDark} alt="" />
        <img className="mark mark-on-light" src={markLight} alt="" />
        <span className="wordmark">pagehog</span>
      </div>
      <nav className="nav" aria-label="Tools">
        {main.map(item)}
      </nav>
      <div className="nav-footer">
        {settings ? item(settings) : null}
        <IconButton
          icon="sidebar"
          label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
          onClick={onToggle}
        />
      </div>
    </aside>
  );
}
