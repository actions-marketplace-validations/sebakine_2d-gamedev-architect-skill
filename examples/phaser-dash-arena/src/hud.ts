export function formatScore(score: number): string {
  return `Score: ${Math.max(0, Math.floor(score))}`;
}
