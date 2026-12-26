import { afterEach, describe, expect, it, vi } from "vitest";
import { loadDataset } from "./datasets";
import { formatPatch } from "./strings";

const fixture = {
    date: "2026-12-10T00:00:00Z",
    version: "16.24.1",
    championData: { 1: {} },
    itemData: {},
    runeData: {},
    runePathData: {},
    statShardData: {},
    summonerSpellData: {},
};

function mockCache(response?: Response) {
    const cache = { match: vi.fn().mockResolvedValue(response), put: vi.fn() };
    vi.stubGlobal("caches", { open: async () => cache });
    return cache;
}

afterEach(() => {
    vi.unstubAllGlobals();
});

describe("dataset refresh", () => {
    it("shows the cached result before the network finishes and reuses unchanged data", async () => {
        const cache = mockCache(Response.json(fixture));
        let finish!: (response: Response) => void;
        vi.stubGlobal(
            "fetch",
            () =>
                new Promise<Response>((resolve) => {
                    finish = resolve;
                }),
        );
        const show = vi.fn();
        const result = loadDataset(
            "current-patch",
            show,
            new AbortController().signal,
        );
        await vi.waitFor(() => expect(show).toHaveBeenCalledWith(fixture));
        finish(Response.json(fixture));
        expect(await result).toBe(show.mock.calls[0][0]);
        expect(cache.put).not.toHaveBeenCalled();
    });

    it.each([new Response(null, { status: 503 }), Response.json({})])(
        "keeps the last good result on HTTP or payload failure",
        async (response) => {
            const cache = mockCache(Response.json(fixture));
            vi.stubGlobal("fetch", async () => response);
            const show = vi.fn();
            await expect(
                loadDataset("30-days", show, new AbortController().signal),
            ).rejects.toThrow();
            expect(show).toHaveBeenCalledWith(fixture);
            expect(cache.put).not.toHaveBeenCalled();
        },
    );

    it("saves a valid response under the versioned dataset URL", async () => {
        const cache = mockCache();
        vi.stubGlobal("fetch", async () => Response.json(fixture));
        await loadDataset("30-days", vi.fn(), new AbortController().signal);
        expect(cache.put).toHaveBeenCalledWith(
            expect.stringMatching(/\/v\d+\/30-days\.json$/),
            expect.any(Response),
        );
    });

    it("can load without persistent storage", async () => {
        vi.stubGlobal("caches", undefined);
        vi.stubGlobal("fetch", async () => Response.json(fixture));
        expect(
            await loadDataset(
                "current-patch",
                vi.fn(),
                new AbortController().signal,
            ),
        ).toEqual(fixture);
    });
});

it("formats Riot versions without double converting public patch numbers", () => {
    expect(formatPatch("16.24.1")).toBe("26.24");
    expect(formatPatch("26.24")).toBe("26.24");
    expect(formatPatch("unknown")).toBe("unknown");
    expect(formatPatch()).toBe("");
});
