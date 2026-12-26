import { expect, it, vi } from "vitest";
import { Role } from "@draftgap/core/src/models/Role";
import { createDraftContext } from "./DraftContext";

const resetDraftFilters = vi.fn();
const setCurrentDraftView = vi.fn();
vi.mock("./DraftFiltersContext", () => ({
    useDraftFilters: () => ({ resetDraftFilters }),
}));
vi.mock("./DraftViewContext", () => ({
    useDraftView: () => ({ setCurrentDraftView }),
}));
vi.mock("../hooks/useMedia", () => ({
    useMedia: () => ({ isMobileLayout: () => false }),
}));
vi.mock("./DatasetContext", () => ({
    useDataset: () => ({ dataset: () => ({ championData: { 1: {}, 2: {} } }) }),
}));

it("locks and unlocks roles without moving the selection or losing a hover", () => {
    const draft = createDraftContext();
    draft.pickChampion("ally", 0, "1", Role.Top, {
        reportEvent: false,
        updateView: false,
    });
    draft.hoverChampion("ally", 1, "2", undefined);
    draft.select("opponent", 3);
    vi.clearAllMocks();

    draft.togglePickRole("ally", 1, Role.Top);
    expect(draft.allyTeam[0].role).toBeUndefined();
    expect(draft.allyTeam[0].championKey).toBe("1");
    expect(draft.allyTeam[1].role).toBe(Role.Top);
    draft.togglePickRole("ally", 1, Role.Top);
    expect(draft.allyTeam[1].role).toBeUndefined();
    expect(draft.allyTeam[1].hoverKey).toBe("2");
    expect(draft.selection).toEqual({ team: "opponent", index: 3 });
    expect(resetDraftFilters).not.toHaveBeenCalled();
    expect(setCurrentDraftView).not.toHaveBeenCalled();
});
