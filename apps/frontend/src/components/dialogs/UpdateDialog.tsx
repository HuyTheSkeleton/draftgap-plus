import { Component, createSignal, onMount, Show } from "solid-js";
import {
    checkUpdate,
    installUpdate,
    UpdateManifest,
} from "@tauri-apps/api/updater";
import { relaunch } from "@tauri-apps/api/process";
import { Button } from "../common/Button";
import {
    Dialog,
    DialogContent,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from "../common/Dialog";

export const UpdateDialog: Component = () => {
    const [manifest, setManifest] = createSignal<UpdateManifest>();
    const [installing, setInstalling] = createSignal(false);
    const [error, setError] = createSignal<string>();

    onMount(async () => {
        // Tauri v1 injects its IPC bridge even without the global JS API.
        if (!("__TAURI_IPC__" in window)) return;
        try {
            const update = await checkUpdate();
            if (update.shouldUpdate) setManifest(update.manifest);
        } catch (err) {
            console.warn("Could not check for DraftGap+ updates", err);
        }
    });

    const dismiss = () => {
        if (!installing()) setManifest(undefined);
    };

    const update = async () => {
        if (installing() || !manifest()) return;
        setInstalling(true);
        try {
            await installUpdate();
        } catch (err) {
            console.error("Could not install DraftGap+ update", err);
            setError("Update failed. Restart DraftGap+ to try again.");
            setInstalling(false);
            return;
        }
        try {
            await relaunch();
        } catch (err) {
            console.error("Could not restart DraftGap+", err);
            setError("Update installed. Please restart DraftGap+ manually.");
            setInstalling(false);
        }
    };

    return (
        <Dialog open={!!manifest()} onOpenChange={(open) => !open && dismiss()}>
            <DialogContent canClose={false}>
                <DialogHeader>
                    <DialogTitle>Update available</DialogTitle>
                </DialogHeader>
                <p class="text-xl text-neutral-300">
                    DraftGap+ {manifest()?.version} is available. Updating will
                    restart the app.
                </p>
                <Show when={manifest()?.body}>
                    <p class="whitespace-pre-wrap break-words text-neutral-300">
                        {manifest()?.body}
                    </p>
                </Show>
                <DialogFooter>
                    <Show
                        when={!installing()}
                        fallback={<p role="status">Installing update…</p>}
                    >
                        <Show
                            when={!error()}
                            fallback={
                                <>
                                    <p role="alert">{error()}</p>
                                    <Button onClick={dismiss}>Close</Button>
                                </>
                            }
                        >
                            <Button variant="secondary" onClick={dismiss}>
                                Remind me later
                            </Button>
                            <Button onClick={update}>Update</Button>
                        </Show>
                    </Show>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    );
};
