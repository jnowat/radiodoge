/** Window title text: version plus live connection state, shown in the Windows taskbar and Alt+Tab. */

export type TitleState = {
  version: string;
  status: 'connected' | 'connecting' | 'reconnecting' | 'disconnected' | 'error' | string;
  port?: string | null;
  node?: string | null;
  gatewayMode?: boolean;
};

export function windowTitle(st: TitleState): string {
  const base = `RadioDoge v${st.version}`;
  const port = st.port?.trim() || '';
  switch (st.status) {
    case 'connected': {
      const parts = [port || 'connected'];
      if (st.node) parts.push(`node ${st.node}`);
      if (st.gatewayMode) parts.push('gateway');
      return `${base} — ${parts.join(' · ')}`;
    }
    case 'connecting':
      return `${base} — connecting${port ? ` to ${port}` : ''}…`;
    case 'reconnecting':
      return `${base} — reconnecting${port ? ` (${port})` : ''}…`;
    case 'error':
      return `${base} — connection error`;
    default:
      return `${base} — not connected`;
  }
}
