import { DATASET_VERSION, Dataset } from "@draftgap/core/src/models/dataset/Dataset";

export type DatasetName = "current-patch" | "30-days";

async function parseDataset(response: Response): Promise<Dataset> {
    if (!response.ok) throw new Error(`Dataset HTTP ${response.status}`);
    const data: Dataset = await response.json();
    if (
        typeof data?.version !== "string" || !data.version ||
        !Number.isFinite(Date.parse(data.date)) ||
        !data.championData || !Object.keys(data.championData).length ||
        !data.itemData || !data.runeData || !data.runePathData ||
        !data.statShardData || !data.summonerSpellData
    ) {
        throw new Error("Invalid dataset response");
    }
    return data;
}

export async function loadDataset(
    name: DatasetName,
    showCached: (data: Dataset) => void,
    signal: AbortSignal
): Promise<Dataset> {
    const url = `https://bucket.draftgap.com/datasets/v${DATASET_VERSION}/${name}.json`;
    // Start both reads together. Never let a slow disk read replace fresh data.
    const network = fetch(url, { signal, cache: "no-cache" });
    let fresh = false;
    let cached: Dataset | undefined;
    const storage = Promise.resolve().then(() => caches.open("draftgap-datasets"));
    const restore = storage.then(async (cache) => {
        const response = await cache.match(url);
        if (!response || fresh || signal.aborted) return;
        cached = await parseDataset(response);
        if (!fresh && !signal.aborted) showCached(cached);
    }).catch(() => undefined); // Storage may be disabled or corrupt.

    try {
        const response = await network;
        const copy = response.clone();
        const data = await parseDataset(response);
        fresh = true;
        // Preserve object identity so an unchanged refresh doesn't rerun scoring.
        if (cached?.date === data.date && cached.version === data.version) return cached;
        if (!signal.aborted) {
            void storage.then((cache) => cache.put(url, copy)).catch(() => undefined);
        }
        return data;
    } catch (error) {
        await restore;
        throw error;
    }
}
