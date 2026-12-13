// Retard ou avance sur les temps du BO. Le BO dit à quelle heure de jeu atteindre chaque étape
// (champ « time ») : l'écart se mesure quand le joueur arrive sur une étape, puis se reporte
// sur l'étape suivante (« vers 4:05 au lieu de 3:40 »).

import { parseTime, type BuildOrderStep } from "./buildOrder";

/** En dessous de cet écart (secondes), le joueur est dans les temps. */
export const ON_TIME_SECONDS = 5;

export interface Pace {
  /** Secondes de retard (positif) ou d'avance (négatif) à l'arrivée sur l'étape. */
  delta: number;
  /** Prochaine étape qui a un temps : heure prévue par le BO, et heure attendue avec ce retard. */
  next: { index: number; planned: number; expected: number } | null;
}

/** Heure de jeu prévue de chaque étape (secondes), ou null si le BO n'en donne pas. */
export function plannedTimes(steps: BuildOrderStep[]): (number | null)[] {
  return steps.map((step) => (step.time === undefined ? null : parseTime(step.time)));
}

/**
 * Retard ou avance du joueur arrivé sur l'étape `index` à l'heure de jeu `enteredAt`, ou null
 * si l'étape n'a pas de temps. Une étape prévue à 0:00 ne mesure rien (BoGo lancé avant la
 * partie, ou BO qui ne donne que le départ).
 */
export function paceAt(steps: BuildOrderStep[], index: number, enteredAt: number): Pace | null {
  const times = plannedTimes(steps);
  const planned = times[index];
  if (planned === null || planned === undefined || planned <= 0) return null;
  const delta = enteredAt - planned;
  const nextIndex = times.findIndex((t, i) => i > index && t !== null && t > planned);
  const next =
    nextIndex < 0 ? null : { index: nextIndex, planned: times[nextIndex]!, expected: times[nextIndex]! + delta };
  return { delta, next };
}

/** 25 → « 0:25 de retard », -70 → « 1:10 d'avance », 3 → « dans les temps ». */
export function paceLabel(delta: number): string {
  if (Math.abs(delta) < ON_TIME_SECONDS) return "dans les temps";
  const s = Math.abs(Math.round(delta));
  const text = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  return delta > 0 ? `${text} de retard` : `${text} d'avance`;
}
