import { describe, expect, it } from "vitest";
import type { BuildOrderStep } from "./buildOrder";
import { paceAt, paceLabel, plannedTimes } from "./pace";

const step = (time?: string): BuildOrderStep => ({
  population_count: -1,
  villager_count: -1,
  age: 1,
  resources: { food: 0, wood: 0, gold: 0, stone: 0 },
  notes: [],
  time,
});

describe("retard sur les temps du BO", () => {
  const steps = [step("0:00"), step("1:28"), step(), step("1:55"), step("2:12")];

  it("lit les temps prévus, null pour une étape sans temps", () => {
    expect(plannedTimes(steps)).toEqual([0, 88, null, 115, 132]);
  });

  it("mesure l'écart à l'arrivée sur l'étape et le reporte sur la suivante qui a un temps", () => {
    // Étape 2 (prévue 1:28) atteinte à 1:53 : 25 s de retard ; l'étape 4 (1:55) vers 2:20.
    expect(paceAt(steps, 1, 113)).toEqual({ delta: 25, next: { index: 3, planned: 115, expected: 140 } });
    // En avance de 10 s sur la dernière étape : rien après.
    expect(paceAt(steps, 4, 122)).toEqual({ delta: -10, next: null });
  });

  it("ne mesure rien sur une étape sans temps, ni sur le départ à 0:00", () => {
    expect(paceAt(steps, 2, 100)).toBeNull();
    expect(paceAt(steps, 0, 20)).toBeNull();
  });

  it("écrit l'écart en clair", () => {
    expect(paceLabel(25)).toBe("0:25 de retard");
    expect(paceLabel(-70)).toBe("1:10 d'avance");
    expect(paceLabel(3)).toBe("dans les temps");
    expect(paceLabel(-4)).toBe("dans les temps");
  });
});
