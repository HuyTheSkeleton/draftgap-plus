// Run from native/ with the workspace dependencies installed. Never rewrite a baseline.
require("tsx/cjs");
const fs = require("node:fs");
const { execFileSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const { transformSync } = require("../../apps/frontend/node_modules/esbuild");
const { analyzeDraft } = require("../../packages/core/src/draft/analysis.ts");
const {
  analyzeDraftExtra,
} = require("../../packages/core/src/draft/extra-analysis.ts");
const {
  getSuggestions,
} = require("../../packages/core/src/draft/suggestions.ts");
const {
  ratingToWinrate,
} = require("../../packages/core/src/rating/ratings.ts");
const { RiskLevel } = require("../../packages/core/src/risk/risk-level.ts");

const reference = "bb7426c8bc553b36344c73fbda706a7ee63125e5"; // v4.6.0
execFileSync("git", [
  "--no-pager",
  "diff",
  "--exit-code",
  reference,
  "--",
  "../packages/core/src",
  "../apps/frontend/src",
]);
// Execute the private tier function without importing Solid providers or editing Tauri.
const source = fs.readFileSync(
  "../apps/frontend/src/contexts/DraftSuggestionsContext.tsx",
  "utf8",
);
const tiers = source.match(
  /const TIER_CONFIG:[\s\S]*?(?=export function createDraftSuggestionsContext)/,
)[0];
const assignTiers = new Function(
  "ratingToWinrate",
  transformSync(tiers, { loader: "ts" }).code + "\nreturn assignTiers;",
)(ratingToWinrate);

const hashes = {};
function load(name) {
  const bytes = fs.readFileSync(`target/${name}.json`);
  hashes[name] = createHash("sha256").update(bytes).digest("hex");
  return JSON.parse(bytes);
}
const current = load("current-patch");
const history = load("30-days");
const allies = ["86", "64", "103", "22", "412"];
const enemies = ["122", "254", "238", "222", "89"];
const empty = Array(5).fill(null);
const mid = (key) => [null, null, key, null, null];
const cases = [
  ["empty", empty, empty],
  ["ahri", mid("103"), empty],
  ["matchup", mid("103"), mid("238")],
  ["full", allies, enemies],
  ["opponent", enemies, allies],
];
const partial = ["86", null, "103", "22", null];
const against = [null, "254", "238", null, "89"];
for (const risk of RiskLevel.keys())
  cases.push([RiskLevel[risk], partial, against, risk]);
cases.push(
  ["pairs-only", partial, against, 2, true],
  ["low-cutoff", partial, against, 2, false, 1000],
);

function metrics(result) {
  return [
    result.winrate,
    ...[
      result.allyChampionRating,
      result.matchupRating,
      result.allyDuoRating,
    ].map((x) => ratingToWinrate(x.totalRating)),
  ];
}
function snapshot(patch, days) {
  const picks = (slots) =>
    new Map([...slots.entries()].filter(([, key]) => key));
  return cases.map(
    ([name, team, enemy, risk = 2, ignore = false, minGames = 7500]) => {
      const config = {
        riskLevel: RiskLevel[risk],
        ignoreChampionWinrates: ignore,
        minGames,
      };
      const args = [patch, days, picks(team), picks(enemy), config];
      const rows = assignTiers(getSuggestions(...args));
      return {
        name,
        team,
        enemy,
        risk,
        ignore,
        minGames,
        summary: metrics(analyzeDraft(...args)),
        scaling: args[2].size
          ? analyzeDraftExtra(...args).ratingByTime.map((t) =>
              ratingToWinrate(t.totalRating),
            )
          : null,
        rows: rows.map((r) => [
          r.championKey,
          r.role,
          r.tier,
          metrics(r.draftResult),
        ]),
      };
    },
  );
}

// Keep a small offline dataset for CI: one role per champion and only relevant pairs.
const roster = [allies, enemies, ["14", "30", "157", "51", "40"]];
function subset(data) {
  const championData = {};
  for (const team of roster)
    team.forEach((key, role) => {
      const { id, name, statsByRole } = data.championData[key];
      const { games, wins, statsByTime, matchup, synergy } = statsByRole[role];
      const pairs = (table) =>
        Object.fromEntries(
          allies.map((_, index) => [
            index,
            Object.fromEntries(
              roster
                .map((t) => [t[index], table[index]?.[t[index]]])
                .filter(([, stats]) => stats),
            ),
          ]),
        );
      championData[key] = {
        id,
        name,
        statsByRole: {
          [role]: {
            games,
            wins,
            statsByTime,
            matchup: pairs(matchup),
            synergy: pairs(synergy),
          },
        },
      };
    });
  return { version: data.version, championData };
}
const patch = subset(current),
  days = subset(history);
const output = {
  reference,
  hashes,
  patch,
  days,
  small: snapshot(patch, days),
  full: snapshot(current, history),
};
// One line per candidate keeps changes to the ranking reviewable.
const json = JSON.stringify(output, null, 2).replace(
  /\[\s+"\d+",\s+\d,\s+"[SABCD]\+?",\s+\[[^\]]+\]\s+\]/g,
  (row) => JSON.stringify(JSON.parse(row)),
);
fs.writeFileSync("target/reference.json", json + "\n", { flag: "wx" });
