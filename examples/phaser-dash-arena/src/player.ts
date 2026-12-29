export interface DashState {
  cooldownMs: number;
  isDashing: boolean;
}

export function triggerDash(state: DashState): DashState {
  if (state.cooldownMs > 0 || state.isDashing) {
    return state;
  }
  return { cooldownMs: 800, isDashing: true };
}
