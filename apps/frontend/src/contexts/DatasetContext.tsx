import {
    JSXElement,
    createContext,
    createEffect,
    createSignal,
    onCleanup,
    useContext,
} from "solid-js";
import { Dataset } from "@draftgap/core/src/models/dataset/Dataset";
import { DatasetName, loadDataset } from "../utils/datasets";

function createDatasetSource(name: DatasetName) {
    const [data, setData] = createSignal<Dataset>();
    const [status, setStatus] = createSignal<"loading" | "ready" | "failed">(
        "loading",
    );
    let request: AbortController;
    onCleanup(() => request.abort());

    async function refresh() {
        setStatus("loading");
        request = new AbortController();
        const timeout = setTimeout(() => request.abort(), 30000);
        try {
            const result = await loadDataset(name, setData, request.signal);
            setData(result);
            setStatus("ready");
        } catch (error) {
            console.warn(`Could not refresh ${name}`, error);
            setStatus("failed");
        } finally {
            clearTimeout(timeout);
        }
    }

    void refresh();
    return { data, status, retry: () => status() === "failed" && refresh() };
}

function createDatasetContext() {
    const current = createDatasetSource("current-patch");
    const history = createDatasetSource("30-days");
    const dataset = current.data;
    const dataset30Days = history.data;
    const sources = [current, history];
    const hasError = () =>
        sources.some((s) => s.status() === "failed" && !s.data());

    const retry = () => sources.forEach((s) => s.retry());

    const isLoaded = () =>
        dataset() !== undefined && dataset30Days() !== undefined;

    createEffect(() => {
        const debugWindow = window as Window & {
            DRAFTGAP_DEBUG?: Record<string, unknown>;
        };
        Object.assign((debugWindow.DRAFTGAP_DEBUG ??= {}), {
            dataset,
            dataset30Days,
        });
    });

    return {
        dataset,
        dataset30Days,
        isLoaded,
        hasError,

        retry,
    };
}

const DatasetContext = createContext<ReturnType<typeof createDatasetContext>>();

export function DatasetProvider(props: { children: JSXElement }) {
    return (
        <DatasetContext.Provider value={createDatasetContext()}>
            {props.children}
        </DatasetContext.Provider>
    );
}

export function useDataset() {
    const useCtx = useContext(DatasetContext);
    if (!useCtx) throw new Error("No DatasetContext found");

    return useCtx;
}
