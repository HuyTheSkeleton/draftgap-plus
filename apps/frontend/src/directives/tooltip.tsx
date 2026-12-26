import { Placement } from "@popperjs/core";
import { Accessor, batch, JSX, onCleanup, onMount } from "solid-js";
import { useTooltip } from "../contexts/TooltipContext";

type HelpPopoverParams = {
    content: JSX.Element | null;
    placement?: Placement;
    delay?: number;
};

export function tooltip(
    el: HTMLElement,
    accessor: Accessor<HelpPopoverParams>,
    waitForMovement?: () => boolean,
) {
    const {
        popoverTarget,
        setPopoverContent,
        setPopoverPlacement,
        setPopoverTarget,
        setPopoverVisible,
    } = useTooltip();

    let timeout: NodeJS.Timeout | undefined;

    let hideFrame = 0;

    const hide = () => {
        if (popoverTarget() === el) setPopoverVisible(false);
    };

    const onHover = () => {
        clearTimeout(timeout);
        cancelAnimationFrame(hideFrame);
        const { content, placement, delay = 300 } = accessor();
        if (content == null) {
            hide();
            return;
        }
        const show = () =>
            batch(() => {
                setPopoverContent(content);
                setPopoverPlacement(placement ?? "top");
                setPopoverTarget(el);
                setPopoverVisible(true);
            });
        if (delay === 0) show();
        else timeout = setTimeout(show, delay);
    };

    const onEnter = (event: MouseEvent) => {
        // Replacing rows under a stationary pointer generates a native mouseenter.
        // Synthetic enters are intentional keyboard previews.
        if (event.isTrusted && waitForMovement?.()) {
            el.addEventListener("mousemove", onHover, { once: true });
            return;
        }
        onHover();
    };

    const onHoverLeave = () => {
        el.removeEventListener("mousemove", onHover);
        clearTimeout(timeout);
        // Let the next row take over the mounted popover before starting a fade-out.
        hideFrame = requestAnimationFrame(hide);
    };

    onMount(() => {
        el.addEventListener("mouseleave", onHoverLeave);
        el.addEventListener("mouseenter", onEnter);
    });

    onCleanup(() => {
        el.removeEventListener("mouseleave", onHoverLeave);
        el.removeEventListener("mouseenter", onEnter);
        el.removeEventListener("mousemove", onHover);
        clearTimeout(timeout);
        cancelAnimationFrame(hideFrame);
        hide();
    });
}
