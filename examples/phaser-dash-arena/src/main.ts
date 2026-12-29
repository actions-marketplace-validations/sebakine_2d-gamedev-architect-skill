import { triggerDash } from './player';
import { formatScore } from './hud';

export function bootDemo(): string {
  const next = triggerDash({ cooldownMs: 0, isDashing: false });
  return `${formatScore(next.isDashing ? 10 : 0)}`;
}
