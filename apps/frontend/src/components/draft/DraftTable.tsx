import {
    CellContext,
    ColumnDef,
    createSolidTable,
    getCoreRowModel,
    getSortedRowModel,
    Row,
    SortingState,
} from "@tanstack/solid-table";
import { useTooltip } from "../../contexts/TooltipContext";
import { useDraft } from "../../contexts/DraftContext";
import { Role } from "@draftgap/core/src/models/Role";
import { Suggestion } from "@draftgap/core/src/draft/suggestions";
import { getStats } from "@draftgap/core/src/draft/utils";
import { tooltip } from "../../directives/tooltip";

tooltip;
import { Table } from "../common/Table";
import ChampionCell from "../common/ChampionCell";
import { RoleCell } from "../common/RoleCell";
import { batch, createEffect, createSignal, onCleanup, onMount, Show, JSX, getOwner, runWithOwner } from "solid-js";
import { Icon } from "solid-heroicons";
import { star } from "solid-heroicons/solid";
import { star as starOutline } from "solid-heroicons/outline";
import { RatingText } from "../common/RatingText";
import { createMustSelectToast } from "../../utils/toast";
import { useUser } from "../../contexts/UserContext";
import { useDraftSuggestions } from "../../contexts/DraftSuggestionsContext";
import { useDataset } from "../../contexts/DatasetContext";
import { useDraftFilters } from "../../contexts/DraftFiltersContext";
import { informationCircle } from "solid-heroicons/solid-mini";
import { Dialog } from "../common/Dialog";
import { ChampionDraftAnalysisDialog } from "../dialogs/ChampionDraftAnalysisDialog";
import { Team } from "@draftgap/core/src/models/Team";
import { championName } from "../../utils/i18n";
import { useDraftAnalysis } from "../../contexts/DraftAnalysisContext";
import { ratingToWinrate } from "@draftgap/core/src/rating/ratings";
import { useTraining } from "../../contexts/TrainingContext";

export default function DraftTable() {
    const owner = getOwner();
    const { setPopoverVisible, setPopoverTarget } = useTooltip();
    let waitingForMovement = false;
    const { dataset } = useDataset();
    const { allyDraftAnalysis, opponentDraftAnalysis } = useDraftAnalysis();
    const {
        isTrainingMode,
        playerRole,
        trainingSuggestions,
        trainingFeedbackPending,
        trainingInsightIndex,
        setTrainingInsightIndex,
        pickedChampionKey,
    } = useTraining();
    
    const currentTeamRating = () => {
        const analysis = selection.team === "opponent" 
            ? opponentDraftAnalysis() 
            : allyDraftAnalysis();
        return analysis?.totalRating ?? 0;
    };
    const { selection, pickChampion, select, bans, ownedChampions } =
        useDraft();
    const {
        search,
        setSearch,
        roleFilter,
        setRoleFilter,
        favouriteFilter,
        setFavouriteFilter,
    } = useDraftFilters();
    const { allySuggestions, opponentSuggestions } = useDraftSuggestions();
    const { isFavourite, setFavourite, config } = useUser();

    const suggestions = () => {
        if (isTrainingMode()) {
            return trainingSuggestions();
        }

        return selection.team === "opponent"
            ? opponentSuggestions()
            : allySuggestions();
    };

    const ownsChampion = (championKey: string) =>
        ownedChampions().size === 0 || ownedChampions().has(championKey);

    const filteredSuggestions = () => {
        let filtered = suggestions();
        if (!dataset()) {
            return filtered;
        }

        if (search()) {
            const str = search()
                .replaceAll(/[^a-zA-Z0-9\u4e00-\u9fff]/g, "")
                .toLowerCase();
            filtered = filtered.filter((s) => {
                const champion = dataset()!.championData[s.championKey];
                return (
                    champion.name
                        .replaceAll(/[^a-zA-Z0-9\u4e00-\u9fff]/g, "")
                        .toLowerCase()
                        .includes(str) ||
                    championName(champion, config)
                        .replaceAll(/[^a-zA-Z0-9\u4e00-\u9fff]/g, "")
                        .toLowerCase()
                        .includes(str)
                );
            });
        }

        if (isTrainingMode()) {
            filtered = filtered.filter((s) => s.role === playerRole());
        } else if (roleFilter() !== undefined) {
            filtered = filtered.filter((s) => s.role === roleFilter());
        }

        if (!isTrainingMode() && favouriteFilter()) {
            filtered = filtered.filter((s) =>
                isFavourite(s.championKey, s.role)
            );
        }

        if (!isTrainingMode() && config.showFavouritesAtTop) {
            filtered = [...filtered].sort((a, b) => {
                const aFav = isFavourite(a.championKey, a.role);
                const bFav = isFavourite(b.championKey, b.role);
                if (aFav && !bFav) return -1;
                else if (!aFav && bFav) return 1;
                else return 0;
            });
        }

        if (!isTrainingMode() && config.banPlacement === "hidden") {
            filtered = filtered.filter((s) => !bans.includes(s.championKey));
        } else if (!isTrainingMode() && config.banPlacement === "bottom") {
            filtered = [...filtered].sort((a, b) => {
                const aBanned = bans.includes(a.championKey);
                const bBanned = bans.includes(b.championKey);
                if (aBanned && !bBanned) return 1;
                else if (!aBanned && bBanned) return -1;
                else return 0;
            });
        }

        if (!isTrainingMode() && config.unownedPlacement === "hidden") {
            filtered = filtered.filter((s) => ownsChampion(s.championKey));
        } else if (!isTrainingMode() && config.unownedPlacement === "bottom") {
            filtered = [...filtered].sort((a, b) => {
                const aUnowned = !ownsChampion(a.championKey);
                const bUnowned = !ownsChampion(b.championKey);
                if (aUnowned && !bUnowned) return 1;
                else if (!aUnowned && bUnowned) return -1;
                else return 0;
            });
        }

        if (isTrainingMode() && !trainingFeedbackPending()) {
            filtered = [...filtered].sort((a, b) =>
                dataset()!.championData[a.championKey].name.localeCompare(
                    dataset()!.championData[b.championKey].name
                )
            );
        }

        return filtered;
    };

    const [analysisPick, _setAnalysisPick] = createSignal<{
        team: Team;
        championKey: string;
    }>();
    const [showAnalysisPick, setShowAnalysisPick] = createSignal(false);
    const [savedRoleFilter, setSavedRoleFilter] = createSignal<Role>();

    function setAnalysisPick(
        pick:
            | { team: Team; championKey: string; role: Role | undefined }
            | undefined
    ) {
        batch(() => {
            if (!pick) {
                pickChampion(
                    selection.team!,
                    selection.index,
                    undefined,
                    undefined,
                    {
                        updateSelection: false,
                        resetFilters: false,
                        reportEvent: false,
                        updateView: false,
                    }
                );
                setRoleFilter(savedRoleFilter());
                setSavedRoleFilter(undefined);
                setShowAnalysisPick(false);
                return;
            }
            if (pick.role !== undefined) {
                setSavedRoleFilter(roleFilter());
                pickChampion(
                    selection.team!,
                    selection.index,
                    pick.championKey,
                    pick.role,
                    {
                        updateSelection: false,
                        resetFilters: false,
                        reportEvent: false,
                        updateView: false,
                    }
                );
            }
            _setAnalysisPick(pick);
            setShowAnalysisPick(true);
        });
    }

    const columns: () => ColumnDef<Suggestion>[] = () => [
        ...(isTrainingMode() && trainingFeedbackPending()
            ? ([
                  {
                      id: "rank",
                      header: "#",
                      cell: (info: CellContext<Suggestion, unknown>) => (
                          <div class="text-right text-neutral-400 tabular-nums font-semibold">
                              {info.row.index + 1}
                          </div>
                      ),
                      meta: {
                          headerClass: "w-1 text-right",
                          cellClass: "w-1",
                      },
                      enableSorting: false,
                  },
              ] as ColumnDef<Suggestion>[])
            : []),
        {
            id: "favourite",
            header: () => (
                <button
                    class="inline-flex group"
                    onClick={() => setFavouriteFilter(!favouriteFilter())}
                >
                    <Icon
                        path={star}
                        class="w-6 inline group-hover:opacity-80 transition duration-200 ease-out"
                        classList={{
                            "opacity-50": !favouriteFilter(),
                            "!opacity-100": favouriteFilter(),
                        }}
                    />
                </button>
            ),
            accessorFn: (suggestion) => suggestion,
            cell: (info) => (
                <div class="flex items-center justify-center">
                    <Show
                        when={isFavourite(
                            info.row.original.championKey,
                            info.row.original.role
                        )}
                        fallback={
                            <Icon
                                path={starOutline}
                                class="w-6 opacity-0 group-hover/row:opacity-50 transition duration-200 ease-out group-hover/cell:!opacity-80"
                            />
                        }
                    >
                        <Icon
                            path={star}
                            class="w-6 opacity-50 group-hover/cell:opacity-80 transition duration-200 ease-out"
                        />
                    </Show>
                </div>
            ),
            meta: {
                headerClass: "w-1",
                onClickCell: (
                    e: MouseEvent,
                    info: CellContext<Suggestion, unknown>
                ) => {
                    e.stopPropagation();
                    setFavourite(
                        info.row.original.championKey,
                        info.row.original.role,
                        !isFavourite(
                            info.row.original.championKey,
                            info.row.original.role
                        )
                    );
                },
            },
            enableSorting: false,
        },
        {
            header: "Role",
            accessorFn: (suggestion) => suggestion.role,
            cell: (info) => <RoleCell role={info.getValue<Role>()} />,
            meta: {
                headerClass: "w-1",
            },
            sortDescFirst: false,
        },
        {
            header: "Champion",
            accessorFn: (suggestion) => suggestion.championKey,
            cell: (info) => {
                // Cast to any to access the custom 'tier' property
                const suggestion = info.row.original as any;
                return (
                    <div class="flex items-center gap-2">
                        <ChampionCell championKey={info.getValue<string>()} />
                        <Show when={suggestion.tier && !isTrainingMode()}>
                            {/* Changed text-xs to text-lg (larger) and added italic for style */}
                            <span class={`font-black text-3xl italic ml-1 ${suggestion.tierColor}`}>
                            {suggestion.tier}
    </span>
</Show>
                    </div>
                );
            },
            sortingFn: (a, b, id) =>
                dataset()!.championData[
                    a.getValue<string>(id)
                ].name.localeCompare(
                    dataset()!.championData[b.getValue<string>(id)].name
                ),
        },
        // ----------------------------------
        ...(config.showAdvancedWinrates
            ? ([
                  {
                      header: "Champions",
                      accessorFn: (suggestion) =>
                          suggestion.draftResult.allyChampionRating.totalRating,
                      cell: (info) => (
                          <div class="flex justify-end">
                              <Show
                                  when={!isTrainingMode() || trainingFeedbackPending()}
                                  fallback={<span class="tabular-nums">50.00%</span>}
                              >
                                  <RatingText rating={info.getValue<number>()} />
                              </Show>
                          </div>
                      ),
                  },
                  {
                      header: "Matchups",
                      accessorFn: (suggestion) =>
                          suggestion.draftResult.matchupRating.totalRating,
                      cell: (info) => (
                          <div class="flex justify-end">
                              <Show
                                  when={!isTrainingMode() || trainingFeedbackPending()}
                                  fallback={<span class="tabular-nums">50.00%</span>}
                              >
                                  <RatingText rating={info.getValue<number>()} />
                              </Show>
                          </div>
                      ),
                  },
                  {
                      header: "Duos",
                      accessorFn: (suggestion) =>
                          suggestion.draftResult.allyDuoRating.totalRating,
                      cell: (info) => (
                          <div class="flex justify-end">
                              <Show
                                  when={!isTrainingMode() || trainingFeedbackPending()}
                                  fallback={<span class="tabular-nums">50.00%</span>}
                              >
                                  <RatingText rating={info.getValue<number>()} />
                              </Show>
                          </div>
                      ),
                  },
              ] as ColumnDef<Suggestion>[])
            : []),
            {
            header: "Delta",
            accessorFn: (suggestion) => {
                const baseWinrate = ratingToWinrate(currentTeamRating()) * 100;
                const newWinrate = ratingToWinrate(suggestion.draftResult.totalRating) * 100;
                return newWinrate - baseWinrate;
            },
            cell: (info) => {
                if (isTrainingMode() && !trainingFeedbackPending()) {
                    return (
                        <div class="flex justify-end font-bold text-base text-neutral-400">
                            50.00%
                        </div>
                    );
                }

                const delta = info.getValue<number>();
                const isPositive = delta > 0;
                return (
                    <div 
                        class="flex justify-end font-bold text-base"
                        classList={{
                            "text-green-400": isPositive,
                            "text-red-400": !isPositive,
                            "text-neutral-500": delta === 0
                        }}
                    >
                        {isPositive ? "+" : ""}{delta.toFixed(2)}%
                    </div>
                );
            },
        },
        {
            header: "Winrate",
            accessorFn: (suggestion) => suggestion.draftResult.totalRating,
            cell: (info) => (
                <div class="flex justify-end">
                    <Show
                        when={!isTrainingMode() || trainingFeedbackPending()}
                        fallback={<span class="tabular-nums">50.00%</span>}
                    >
                        <RatingText rating={info.getValue<number>()} />
                    </Show>
                </div>
            ),
        },
        {
            id: "actions",
            cell: (info) => (
                <button
                    tabIndex={-1}
                    onClick={(e) => {
                        e.stopPropagation();
                        setAnalysisPick({
                            team: selection.team!,
                            championKey: info.row.original.championKey,
                            role: info.row.original.role,
                        });
                    }}
                    class="py-2"
                >
                    <Icon
                        path={informationCircle}
                        class="w-5 h-5 opacity-40 hover:opacity-80 transition duration-150 ease-in-out"
                    />
                </button>
            ),
        },
    ];

    const [sorting, setSorting] = createSignal<SortingState>([]);

    createEffect(() => {
        if (isTrainingMode()) {
            setSorting([]);
        }
    });

    const table = createSolidTable({
        get data() {
            return filteredSuggestions();
        },
        get columns() {
            return columns();
        },
        state: {
            get sorting() {
                return sorting();
            },
        },
        onSortingChange: (updater) => {
            if (isTrainingMode()) {
                return;
            }
            setSorting(updater);
        },
        getCoreRowModel: getCoreRowModel(),
        getSortedRowModel: getSortedRowModel(),
    });

    function pick(row: Row<Suggestion>) {
        if (!selection.team) {
            createMustSelectToast();
            return;
        }

        if (isTrainingMode() && trainingFeedbackPending()) {
            return;
        }

        waitingForMovement = true;
        setPopoverVisible(false);
        setPopoverTarget(null);

        if (isTrainingMode()) {
            setSearch("");

            pickChampion(
                selection.team,
                selection.index,
                row.original.championKey,
                row.original.role,
                {
                    updateSelection: false,
                    resetFilters: false,
                    reportEvent: false,
                }
            );

            const draftTableEl = document.getElementById("draft-table");
            if (draftTableEl) {
                draftTableEl.scrollTop = 0;
            }

            document.getElementById("draftTableSearch")?.focus();
            return;
        }

        pickChampion(
            selection.team,
            selection.index,
            row.original.championKey,
            row.original.role
        );

        document.getElementById("draftTableSearch")?.focus();
    }

    onMount(() => {
        const draftTable = document.getElementById("draft-table");

        const onKeyDown = (e: KeyboardEvent) => {
            const activeElement = document.activeElement;
            if (
                activeElement?.tagName === "INPUT" &&
                e.key !== "ArrowUp" &&
                e.key !== "ArrowDown"
            ) {
                return;
            }

            const selectFirstRow = () => {
                (
                    draftTable!.querySelector("tbody tr") as HTMLTableRowElement
                )?.focus();
            };

            if (e.key === "ArrowLeft" || e.key === "h") {
                e.preventDefault();
                select("ally");
            } else if (e.key === "ArrowRight" || e.key === "l") {
                e.preventDefault();
                select("opponent");
            } else if (e.key === "ArrowUp" || e.key === "k") {
                e.preventDefault();
                if (!activeElement || activeElement.tagName !== "TR") {
                    selectFirstRow();
                    return;
                }
                const previous =
                    activeElement.previousSibling as HTMLTableRowElement;
                if (previous.tagName === "TR") {
                    previous.focus();
                }
            } else if (e.key === "ArrowDown" || e.key === "j") {
                e.preventDefault();
                if (!activeElement || activeElement.tagName !== "TR") {
                    selectFirstRow();
                    return;
                }
                const next = activeElement.nextSibling as HTMLTableRowElement;
                if (next.tagName === "TR") {
                    next.focus();
                }
            }
        };
        window.addEventListener("keydown", onKeyDown);
        onCleanup(() => {
            window.removeEventListener("keydown", onKeyDown);
        });
    });

    return (
        <>
            <Table
                table={table}
                onClickRow={
                    isTrainingMode() && trainingFeedbackPending()
                        ? undefined
                        : pick
                }
                rowClassName={(r) => {
                    const classes: string[] = [];

                    if (
                        bans.find((b) => b === r.original.championKey) ||
                        !ownsChampion(r.original.championKey)
                    ) {
                        classes.push("opacity-30");
                    }

                    if (
                        isTrainingMode() &&
                        trainingFeedbackPending() &&
                        pickedChampionKey() === r.original.championKey
                    ) {
                        classes.push("bg-emerald-900/30 ring-2 ring-emerald-400/70");
                    }

                    if (
                        isTrainingMode() &&
                        trainingFeedbackPending() &&
                        trainingInsightIndex() === r.index
                    ) {
                        classes.push(
                            "bg-sky-900/30 ring-2 ring-sky-400/80 ring-inset"
                        );
                    }

                    return classes.join(" ");
                }}
                rowRef={(r, el) => {
                    if ((el as any)._tooltipInitialized) return;
                    (el as any)._tooltipInitialized = true;

                    tooltip(el, () => {
                        waitingForMovement = false;
                        if (isTrainingMode() && !trainingFeedbackPending()) {
                            return { content: null };
                        }

                        return runWithOwner(owner, () => {
                        const suggestion = r.original;
                        const ds = dataset();
                        if (!ds) {
                            return { content: null };
                        }

                        const stats = getStats(
                            ds,
                            suggestion.championKey,
                            suggestion.role
                        );
                        const games = stats.games;
                        const popularityPhrase = "Popular pick";

                        const champRes =
                            suggestion.draftResult.allyChampionRating.championResults.find(
                                (c) => c.championKey === suggestion.championKey
                            );
                        const strengthRating = champRes ? champRes.rating : 0;
                        const strengthPercent = ratingToWinrate(strengthRating) * 100;
                        let strengthPhrase = "Average overall";
                        if (strengthPercent >= 51) strengthPhrase = "Strong overall";
                        else if (strengthPercent <= 49) strengthPhrase = "Weak overall";

                        const synergies = suggestion.draftResult.allyDuoRating.duoResults
                            .filter(
                                (d) =>
                                    d.championKeyA === suggestion.championKey ||
                                    d.championKeyB === suggestion.championKey
                            )
                            .map((d) => {
                                const other =
                                    d.championKeyA === suggestion.championKey
                                        ? d.championKeyB
                                        : d.championKeyA;
                                return { key: other, rating: d.rating };
                            })
                            .sort((a, b) => b.rating - a.rating);

                        const counters = suggestion.draftResult.matchupRating.matchupResults
                            .filter((m) => m.championKeyA === suggestion.championKey)
                            .map((m) => ({ key: m.championKeyB, rating: m.rating }))
                            .sort((a, b) => b.rating - a.rating);

                        const synergyAvg =
                            synergies.reduce((sum, s) => sum + s.rating, 0) /
                            (synergies.length || 1);
                        const PCT_THRESHOLD = 1;
                        let strongSynergies = synergies
                            .filter((s) => {
                                const pct = ratingToWinrate(s.rating) * 100 - 50;
                                return pct >= PCT_THRESHOLD;
                            })
                            .slice(0, 3)
                            .map((s) => {
                                const pct = (ratingToWinrate(s.rating) * 100 - 50).toFixed(1);
                                return (
                                    <span class="inline-flex items-center gap-1 text-green-400 mr-2 align-middle mt-1">
                                        <img 
                                            src={`https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/champion-icons/${s.key}.png`} 
                                            class="w-7 h-7 rounded-none border border-neutral-700 object-cover inline-block"
                                            alt=""
                                        />
                                        <span>(+{pct}%)</span>
                                    </span>
                                );
                            });

                        let weakSynergies = synergies
                            .filter((s) => {
                                const pct = ratingToWinrate(s.rating) * 100 - 50;
                                return pct <= -PCT_THRESHOLD;
                            })
                            .sort((a, b) => a.rating - b.rating)
                            .slice(0, 3)
                            .map((s) => {
                                const pct = (ratingToWinrate(s.rating) * 100 - 50).toFixed(1);
                                return (
                                    <span class="inline-flex items-center gap-1 text-red-400 mr-2 align-middle mt-1">
                                        <img 
                                            src={`https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/champion-icons/${s.key}.png`} 
                                            class="w-7 h-7 rounded-none border border-neutral-700 object-cover inline-block"
                                            alt=""
                                        />
                                        <span>({pct}%)</span>
                                    </span>
                                );
                            });

                        let strongCounters = counters
                            .filter((c) => {
                                const pct = ratingToWinrate(c.rating) * 100 - 50;
                                return pct >= PCT_THRESHOLD;
                            })
                            .slice(0, 3)
                            .map((c) => {
                                const pct = (ratingToWinrate(c.rating) * 100 - 50).toFixed(1);
                                return (
                                    <span class="inline-flex items-center gap-1 text-green-400 mr-2 align-middle mt-1">
                                        <img 
                                            src={`https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/champion-icons/${c.key}.png`} 
                                            class="w-7 h-7 rounded-none border border-neutral-700 object-cover inline-block"
                                            alt=""
                                        />
                                        <span>(+{pct}%)</span>
                                    </span>
                                );
                            });

                        let weakCounters = counters
                            .filter((c) => {
                                const pct = ratingToWinrate(c.rating) * 100 - 50;
                                return pct <= -PCT_THRESHOLD;
                            })
                            .sort((a, b) => a.rating - b.rating)
                            .slice(0, 3)
                            .map((c) => {
                                const pct = (ratingToWinrate(c.rating) * 100 - 50).toFixed(1);
                                return (
                                    <span class="inline-flex items-center gap-1 text-red-400 mr-2 align-middle mt-1">
                                        <img 
                                            src={`https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/champion-icons/${c.key}.png`} 
                                            class="w-7 h-7 rounded-none border border-neutral-700 object-cover inline-block"
                                            alt=""
                                        />
                                        <span>({pct}%)</span>
                                    </span>
                                );
                            });
                        const positive: JSX.Element[] = [];
                        const negative: JSX.Element[] = [];

                        if (!config.ignoreChampionWinrates) {
                            const el = (
                                <div
                                    class={
                                        (strengthPercent >= 50
                                            ? "text-green-400"
                                            : "text-red-400") + " text-base"
                                    }
                                >
                                    • {strengthPhrase} ({strengthPercent.toFixed(1)}%)
                                </div>
                            );
                            if (strengthPercent >= 50) positive.push(el);
                            else negative.push(el);
                        }

                        // popularity thresholds: >75k positive, <10k negative
                        if (games >= 75000) {
                            positive.push(
                                <div class="text-green-400 text-base">
                                    • Popular pick ({games.toLocaleString()} games)
                                </div>
                            );
                        } else if (games <= 10000) {
                            negative.push(
                                <div class="text-red-400 text-base">
                                    • Unpopular pick ({games.toLocaleString()} games)
                                </div>
                            );
                        }

                        if (strongSynergies.length > 0) {
                            positive.push(
                                <div class="text-green-400 text-base">
                                    • Strong with {strongSynergies}
                                </div>
                            );
                        }
                        if (weakSynergies.length > 0) {
                            negative.push(
                                <div class="text-red-400 text-base">
                                    • Weak with {weakSynergies}
                                </div>
                            );
                        }

                        if (strongCounters.length > 0) {
                        positive.push(
                            <div class="text-green-400 text-base">
                                • Strong against {strongCounters}
                            </div>
                        );
                    }
                        if (weakCounters.length > 0) {
                            negative.push(
                                <div class="text-red-400 text-base">
                                    • Weak against {weakCounters}
                                </div>
                            );
                        }

                        const content = (
                            <div class="text-left space-y-1 text-sm">
                                {positive}
                                {negative}
                            </div>
                        );

                        if (positive.length + negative.length === 0) {
                            return { content: null };
                        }
                        return { content, delay: 0 };
                        }) || { content: null };
                    }, () => waitingForMovement);
                    if (!(el as any)._trainingHoverAttached) {
                        (el as any)._trainingHoverAttached = true;
                        const onMouseEnter = () => {
                            if (isTrainingMode() && trainingFeedbackPending()) {
                                setTrainingInsightIndex(r.index);
                            }
                        };

                        const onMouseLeave = (ev: MouseEvent) => {
                            try {
                                const related = ev.relatedTarget as Node | null;
                                const tableEl = el.closest && (el.closest('#draft-table') as HTMLElement | null);
                                if (!tableEl || !related || !tableEl.contains(related)) {
                                    setTrainingInsightIndex(undefined);
                                }
                            } catch {
                                setTrainingInsightIndex(undefined);
                            }
                        };

                        el.addEventListener('mouseenter', onMouseEnter);
                        el.addEventListener('mouseleave', onMouseLeave);
                    }
                }}
                id="draft-table"
            />
            <Dialog
                open={showAnalysisPick()}
                onOpenChange={(open) => {
                    if (!open) setAnalysisPick(undefined);
                }}
            >
                <ChampionDraftAnalysisDialog
                    championKey={analysisPick()!.championKey}
                    team={analysisPick()!.team}
                    openChampionDraftAnalysisModal={(team, championKey) =>
                        setAnalysisPick({ team, championKey, role: undefined })
                    }
                />
            </Dialog>
        </>
    );
}