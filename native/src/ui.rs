slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, ListView, Palette, ScrollView, Switch } from "std-widgets.slint";
    import "../../apps/frontend/public/fonts/Oswald-VariableFont_wght.ttf";
    import "../../apps/frontend/public/fonts/OpenSans-VariableFont_wdth,wght.ttf";

    global Theme {
        out property <string> display: "Oswald";
        out property <string> body: "Open Sans";
        out property <length> normal: 16px;
        out property <length> small: 14px;
        out property <length> heading: 18px;
        out property <duration> feedback: 150ms;
        out property <duration> count-up: 2000ms;
        out property <color> background: #171717;
        out property <color> primary: #191919;
        out property <color> panel: #141414;
        out property <color> surface: #262626;
        out property <color> border: #404040;
        out property <color> text: #f4f4f4;
        out property <color> muted: #a3a3a3;
        out property <color> secondary: #d6b598;
        out property <color> gold: #ffd700;
        out property <color> ally: #3b82f6;
        out property <color> opponent: #ef4444;
        out property <color> gain: #4ade80;
        out property <color> loss: #f87171;

        // Match getRatingClass in apps/frontend/src/utils/rating.ts before display rounding.
        public pure function rating(rate: float) -> color {
            return rate < 0.45 ? #ff4e50 : rate < 0.485 ? #fcb1b2 : rate < 0.515 ? #fafafa
                : rate < 0.53 ? rgb(126, 164, 244) : rate < 0.55 ? #3273fa : rate >= 0.55 ? #ff9b00 : #fafafa;
        }
    }

    export struct Portrait { sheet: image, sx: int, sy: int, w: int, h: int }
    export struct RoleProb { slot: int, label: string }
    export struct Pick { hint-role: int, slot: int, key: string, name: string, role: string, icon: Portrait, art: image, hovering: bool, pinned: bool, roles: [RoleProb] }
    export struct Insight { title: string, message: string, direction: int, has-pair: bool, first: Pick, second: Pick, relation: string, headline: string, first-enemy: bool, second-enemy: bool }
    export struct HoverPair { name: string, icon: Portrait, effect: string, pick: Pick }
    export struct HoverHint { title: string, message: string, direction: int, relation: string, pairs: [HoverPair] }
    export struct PairMark { name: string, icon: Portrait, effect: string, exact: string, direction: int, value: float }
    export struct ScaleRole { pick: Pick, effect: string, direction: int }
    export struct ScalePoint { valid: bool, fraction: float, label: string, roles: [ScaleRole] }
    export struct Row { key: string, slot: int, pick: Pick, tier: string, games: string, games_value: float, delta: string, delta_value: float, rate: string, winrate: float, positive: bool, favorite: bool, unavailable: bool, banned: bool, champions: string, champions_wr: float, matchups: string, matchups_wr: float, duos: string, duos_wr: float, duo: PairMark, matchup: PairMark }
    export struct PoolEntry { key: string, name: string, icon: Portrait, favorite: bool }

    export struct DamageMix { physical: float, magic: float, legend: string }
    export struct Metric { rate: string, winrate: float, title: string, value: string, direction: int, definition: string, available: bool, jump-target: int }
    export struct Reading { title: string, kind: string, adjusted: string, adjusted_wr: float, observed: string, observed_wr: float, has_observed: bool, games: string, risk_label: string, explanation: string }
    export struct Detail { first: Pick, second: Pick, relation: string, games: string, impact: Metric, reading: Reading }
    export struct Report { metrics: [Metric], base: Reading, insights: [HoverHint], lines: [Detail], build: string, summary_note: string, risk_label: string }
    export struct ContributionRow { role: int, pick: Pick, base: string, base_wr: float, has_matchup: bool, matchup: string, matchup_wr: float, has_duo: bool, duo: string, duo_wr: float, total: string, total_wr: float, delta: string, delta_value: float }
    export struct ContributionFooter { valid: bool, label: string, base: string, base_wr: float, has_matchup: bool, matchup: string, matchup_wr: float, has_duo: bool, duo: string, duo_wr: float, total: string, total_wr: float, delta: string, delta_value: float }
    export struct ChampionRow { reading: Reading, role: int, pick: Pick, rate: string, winrate: float, games: string }
    export struct ChampionFooter { valid: bool, label: string, games: string, rate: string, winrate: float }
    export struct MatchupRow { ally-sample: Reading, enemy-sample: Reading, ally: Pick, opponent: Pick, games: string, has_sample: bool, ally_rate: string, ally_wr: float, opponent_rate: string, opponent_wr: float, winner: int }
    export struct MatchupFooter { valid: bool, label: string, games: string, ally_rate: string, ally_wr: float, opponent_rate: string, opponent_wr: float, winner: int }
    export struct DuoRow { reading: Reading, first: Pick, second: Pick, rate: string, winrate: float, games: string, has_sample: bool }
    export struct DuoFooter { valid: bool, label: string, games: string, rate: string, winrate: float }
    component Label inherits Text {
        color: Theme.text; font-size: Theme.normal; vertical-alignment: center;
        overflow: elide;
    }
    component Chip inherits Rectangle {
        in property <bool> enabled: true;
        opacity: enabled ? 1 : 0.45;
        in property <string> caption;
        in property <bool> active;
        in property <color> accent: Theme.ally;
        callback press();
        out property <bool> hovered: hit.has-hover;
        height: 32px; min-width: 42px; border-radius: 5px;
        background: active ? accent.with-alpha(0.16) : hit.has-hover ? Theme.border : Theme.surface;
        animate background, border-color { duration: Theme.feedback; easing: ease-out; }
        border-width: 1px; border-color: active ? accent.with-alpha(0.6) : Theme.border;
        Label { text: root.caption; horizontal-alignment: center; font-size: Theme.small; color: root.active ? root.accent : Theme.text; }
        hit := TouchArea { enabled: root.enabled; mouse-cursor: pointer; clicked => { root.press(); } }
    }
    component SettingButton inherits FocusScope {
        in property <string> caption;
        in property <bool> active;
        in property <color> accent: Theme.ally;
        callback press();
        accessible-role: button;
        accessible-label: root.caption;
        accessible-action-default => { root.press(); }
        key-pressed(event) => {
            if event.text == Key.Return || event.text == " " {
                if !event.repeat { root.press(); }
                return accept;
            }
            return reject;
        }
        out property <bool> highlighted: control.hovered || self.has-focus;
        control := Chip {
            caption: root.caption; active: root.active; accent: root.accent;
            border-color: root.has-focus ? Theme.text : self.active ? self.accent.with-alpha(0.6) : Theme.border;
            press => { root.focus(); root.press(); }
        }
    }
    component HoverTip inherits Rectangle {
        in property <string> caption;
        height: 28px; width: label.preferred-width + 18px;
        background: Theme.surface; border-width: 1px; border-color: Theme.border; border-radius: 4px;
        label := Label { text: root.caption; font-size: Theme.small; horizontal-alignment: center; }
    }
    component FlatAction inherits Rectangle {
        in property <string> caption;
        in property <bool> active;
        in property <length> size: Theme.normal;
        out property <bool> hovered: hit.has-hover;
        out property <color> ink: root.active ? Theme.text : hit.has-hover ? #d4d4d4 : Theme.muted;
        animate ink, background { duration: Theme.feedback; easing: ease-out; }
        callback press();
        accessible-role: button;
        accessible-label: caption;
        accessible-action-default => { root.press(); }
        if root.caption != "" : Label {
            text: root.caption; font-size: root.size; font-weight: 600;
            horizontal-alignment: center; color: root.ink;
        }
        hit := TouchArea { mouse-cursor: pointer; clicked => { root.press(); } }
    }
    component OptionsAction inherits FlatAction {
        for i in 3 : Rectangle {
            width: 4px; height: 4px; y: parent.height / 2 - 10px + i * 8px;
            border-radius: 2px; background: root.ink;
        }
    }
    component Avatar inherits Rectangle {
        in property <Portrait> icon;
        background: Theme.surface; border-radius: 5px; clip: true;
        if root.icon.w > 0 : Image {
            source: root.icon.sheet; source-clip-x: root.icon.sx; source-clip-y: root.icon.sy;
            source-clip-width: root.icon.w; source-clip-height: root.icon.h;
            width: parent.width; height: parent.height; image-fit: cover;
        }
    }
    component PairCell inherits Rectangle {
        in property <PairMark> mark;
        width: 76px;
        if mark.name == "" : Label { text: "—"; horizontal-alignment: center; color: #73737c; }
        if mark.name != "" : HorizontalLayout {
            spacing: 4px;
            VerticalLayout { alignment: center;
                Avatar { width: 23px; height: 23px; icon: root.mark.icon;
                    if root.mark.icon.w == 0 : Label { text: root.mark.name; font-size: 10px; }
                }
            }
            Label { text: root.mark.effect; horizontal-alignment: right; font-weight: 600; font-size: Theme.small;
                color: root.mark.direction > 0 ? Theme.gain : root.mark.direction < 0 ? Theme.loss : Theme.muted;
            }
        }
    }
    component Curve inherits Rectangle {
        in property <[ScalePoint]> points;
        in property <color> tint;
        for sample[i] in root.points : Rectangle {
            x: 0px; y: 0px; width: root.width; height: root.height;
            if i > 0 && sample.valid && root.points[i - 1].valid : Path {
                // Slint fits the viewbox inside the stroke. Keep its coordinates aligned with the markers.
                x: -2px; y: -2px; width: root.width + 4px; height: root.height + 4px;
                viewbox-width: max(1, root.width / 1px); viewbox-height: max(1,root.height / 1px);
                stroke: root.tint; stroke-width: 4px;
                MoveTo { x: (i - 0.5) * root.width / 5px; y: root.points[i - 1].fraction * root.height / 1px; }
                LineTo { x: (i + 0.5) * root.width / 5px; y: sample.fraction * root.height / 1px; }
            }
            if sample.valid : Rectangle {
                x: (i + 0.5) * root.width / 5 - 5px; y: sample.fraction * root.height - 5px;
                width: 10px; height: 10px; border-radius: 5px; background: root.tint; border-width: 2px; border-color: Theme.background;
            }
        }
    }
    // Same 31×31 artwork as the frontend role components.
    component RoleIcon inherits Image {
        in property <int> slot;
        source: slot == 0 ? @image-url("../roles/top.svg") : slot == 1 ? @image-url("../roles/jungle.svg")
            : slot == 2 ? @image-url("../roles/mid.svg") : slot == 3 ? @image-url("../roles/bottom.svg")
            : @image-url("../roles/support.svg");
        image-fit: contain;
    }
    component RoleProbCell inherits Rectangle {
        in property <int> slot;
        in property <string> label;
        in property <bool> active;
        in property <bool> locked;
        callback press();
        horizontal-stretch: 1; height: root.locked ? 40px : 34px;
        if !root.locked : RoleIcon {
            slot: root.slot; width: 18px; height: 18px; y: 1px; x: (parent.width - self.width) / 2;
            opacity: root.active ? 1 : 0.5;
        }
        if !root.locked : Label {
            y: 19px; height: 14px; width: parent.width; horizontal-alignment: center;
            text: root.label; font-size: 10px; color: root.active ? Theme.text : Theme.muted;
        }
        if root.locked : Rectangle {
            background: #141414aa; border-radius: 5px;
            RoleIcon { x: 0px; y: 5px; slot: root.slot; width: 35px; height: 35px; }
            Path { x: 24px; y: 0px; width: 18px; height: 18px; viewbox-width: 16; viewbox-height: 16;
                fill: Theme.text; fill-rule: evenodd; stroke: Theme.panel; stroke-width: 1px;
                commands: "M2 6 H4 V5 A4 4 0 0 1 12 5 V6 H14 V15 H2 Z M6 6 H10 V5 A2 2 0 0 0 6 5 Z";
            }
        }
        hit := TouchArea { mouse-cursor: pointer; clicked => { root.press(); } }
    }
    component SummaryCard inherits Rectangle {
        in property <Metric> metric;
        in property <color> accent: Theme.ally;
        height: 64px; horizontal-stretch: 1;
        background: Theme.primary; border-radius: 6px;
        Rectangle { x: 0px; width: 3px; background: root.accent; }
        VerticalLayout { alignment: center; spacing: 2px;
            Label { text: root.metric.title.to-uppercase(); horizontal-alignment: center; color: Theme.muted; font-size: Theme.small; }
            Label { text: root.metric.rate; horizontal-alignment: center; font-size: 24px; font-weight: 600; color: root.metric.available ? Theme.rating(root.metric.winrate) : Theme.muted; }
        }
    }
    component MetricIcon inherits Rectangle {
        in property <int> kind;
        in property <color> accent: Theme.ally;
        width: 30px; height: 30px; border-radius: 15px;
        background: root.accent.with-alpha(0.22);
        border-width: 1px; border-color: root.accent.with-alpha(0.65);
        Path {
            width: 16px; height: 16px; viewbox-width: 24; viewbox-height: 24;
            stroke: root.accent; stroke-width: 2px;
            commands: root.kind == 0
                ? "M12 11 A4 4 0 1 0 12 3 A4 4 0 1 0 12 11 M4 21 C4 16.5 7.5 14 12 14 C16.5 14 20 16.5 20 21"
                : root.kind == 1
                ? "M4 8 H20 M16 4 L20 8 L16 12 M20 16 H4 M8 12 L4 16 L8 20"
                : root.kind == 2
                ? "M9 11 A3 3 0 1 0 9 5 A3 3 0 1 0 9 11 M16.5 12 A2.5 2.5 0 1 0 16.5 7 A2.5 2.5 0 1 0 16.5 12 M3 20 C3 16.5 5.5 14.5 9 14.5 C12.5 14.5 15 16.5 15 20 M14.5 20 C14.5 17.5 16 16 18 16 C20 16 21.5 17.5 21.5 20"
                : "M3 17 L9 11 L13 15 L21 7 M16 7 H21 V12";
        }
    }
    component OverviewMetricCard inherits FocusScope {
        in property <Metric> metric;
        in property <int> kind;
        in property <string> team-label;
        in property <color> accent: Theme.ally;
        callback jump(int);
        property <bool> clickable: root.metric.jump-target >= 0;
        enabled: root.clickable;
        height: 68px; horizontal-stretch: 1; preferred-width: 0px;
        accessible-role: button;
        accessible-label: root.team-label + " " + root.metric.title + ": " + root.metric.rate + " — " + root.metric.definition;
        accessible-action-default => { if root.clickable { root.jump(root.metric.jump-target); } }
        key-pressed(event) => {
            if root.clickable && (event.text == Key.Return || event.text == " ") {
                if !event.repeat { root.jump(root.metric.jump-target); }
                return accept;
            }
            return reject;
        }
        Rectangle {
            background: !root.clickable ? #161616 : (hit.has-hover || root.has-focus) ? Theme.surface : Theme.primary;
            border-radius: 6px;
            border-width: 1px;
            border-color: root.has-focus ? Theme.text : (hit.has-hover && root.clickable) ? root.accent.with-alpha(0.7) : Theme.border.with-alpha(0.5);
            animate background, border-color { duration: Theme.feedback; easing: ease-out; }
            Rectangle { x: 0px; width: 3px; background: root.clickable ? root.accent : Theme.border; }
            HorizontalLayout {
                padding-left: 9px; padding-right: 7px; padding-top: 4px; padding-bottom: 4px; spacing: 7px;
                VerticalLayout { alignment: center;
                    MetricIcon { kind: root.kind; accent: root.clickable ? root.accent : Theme.muted; }
                }
                VerticalLayout {
                    horizontal-stretch: 1; alignment: center; spacing: 0px;
                    HorizontalLayout {
                        spacing: 4px; height: 15px;
                        Label { text: root.team-label; font-size: 10px; font-weight: 700; color: root.clickable ? root.accent : Theme.muted; }
                        Label { horizontal-stretch: 1; text: root.metric.title.to-uppercase(); font-size: 11px; color: Theme.muted; }
                    }
                    Label {
                        height: 25px;
                        text: root.metric.rate;
                        font-size: 21px; font-weight: 700;
                        color: root.metric.available ? Theme.rating(root.metric.winrate) : Theme.muted;
                    }
                    Label {
                        height: 15px;
                        text: root.metric.definition;
                        font-family: Theme.body; font-size: 10px; color: Theme.muted;
                    }
                }
            }
            hit := TouchArea {
                enabled: root.clickable;
                mouse-cursor: root.clickable ? pointer : default;
                clicked => { root.focus(); root.jump(root.metric.jump-target); }
            }
        }
    }
    component InsightCard inherits Rectangle {
        in property <Insight> item;
        in property <bool> compact: false;
        callback inspect(bool, Pick);
        height: root.compact ? (item.has-pair ? 64px : 56px) : 74px;
        card := Rectangle { height: parent.height - 5px; y: 0px; background: Theme.primary; border-radius: 5px;
            property <color> tint: item.direction > 0 ? Theme.gain : item.direction < 0 ? Theme.loss : Theme.ally;
            Rectangle { x: 0px; width: 3px; background: card.tint; }
            if !item.has-pair : VerticalLayout { padding-left: 14px; padding-right: 10px; alignment: center; spacing: 2px;
                Label { text: item.title.to-uppercase(); font-size: root.compact ? 15px : 19px; font-weight: 700; font-italic: true; color: card.tint; }
                Label { text: item.message; font-family: Theme.body; font-size: root.compact ? 12px : Theme.small; color: Theme.text; wrap: word-wrap; }
            }
            if item.has-pair : VerticalLayout { padding-left: 12px; padding-right: 10px; padding-top: 4px; padding-bottom: 4px; alignment: center; spacing: 3px;
                HorizontalLayout { height: 18px; spacing: 6px;
                    Label { text: item.title.to-uppercase(); font-size: 13px; font-weight: 700; font-italic: true; color: card.tint; }
                    Label { horizontal-stretch: 1; text: item.headline; font-size: 13px; font-weight: 700; horizontal-alignment: right; color: Theme.text; }
                }
                HorizontalLayout { height: 28px; spacing: 6px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            if item.first.icon.w > 0 : VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: item.first.icon; } }
                            Label { text: item.first.name; font-family: Theme.body; font-size: 12px; font-weight: 600; color: Theme.text; }
                        }
                        TouchArea { mouse-cursor: pointer; clicked => { root.inspect(item.first-enemy, item.first); } }
                    }
                    Label { width: 18px; text: item.relation; font-size: 12px; color: Theme.muted; horizontal-alignment: center; }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            if item.second.icon.w > 0 : VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: item.second.icon; } }
                            Label { text: item.second.name; font-family: Theme.body; font-size: 12px; font-weight: 600; color: Theme.text; }
                        }
                        TouchArea { mouse-cursor: pointer; clicked => { root.inspect(item.second-enemy, item.second); } }
                    }
                }
            }
        }
    }
    component TableSortHeader inherits FocusScope {
        in property <string> caption;
        in property <int> column;
        in property <int> active-column: -1;
        in property <bool> descending: true;
        in property <bool> align-right: false;
        in property <bool> align-center: false;
        callback sort(int);
        accessible-role: button;
        accessible-label: "Sort by " + root.caption;
        accessible-action-default => { root.sort(root.column); }
        key-pressed(event) => {
            if event.text == Key.Return || event.text == " " {
                if !event.repeat { root.sort(root.column); }
                return accept;
            }
            return reject;
        }
        Rectangle {
            border-width: root.has-focus ? 1px : 0px;
            border-color: Theme.text;
            border-radius: 3px;
            Label {
                x: 0px; y: 0px; height: parent.height;
                width: parent.width - (root.active-column == root.column ? 10px : 0px);
                text: root.caption;
                horizontal-alignment: root.align-right ? right : root.align-center ? center : left;
                font-size: 12px; font-weight: 600;
                color: root.active-column == root.column || hit.has-hover || root.has-focus ? Theme.gold : Theme.muted;
            }
            if root.active-column == root.column : Label {
                x: parent.width - 10px; y: 0px; width: 10px; height: parent.height;
                text: root.descending ? "▼" : "▲";
                font-size: 8px;
                horizontal-alignment: right;
                color: Theme.gold;
            }
            hit := TouchArea { mouse-cursor: pointer; clicked => { root.focus(); root.sort(root.column); } }
        }
    }
    component ContributionTable inherits Rectangle {
        in property <[ContributionRow]> rows;
        in property <ContributionFooter> footer;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        callback inspect(Pick);
        callback sort(int);
        in property <bool> show-base: true;
        in property <color> accent: Theme.ally;
        background: Theme.primary; border-radius: 6px;
        Rectangle { y: 0px; height: 2px; background: root.accent; }
        VerticalLayout {
            spacing: 0px;
            HorizontalLayout { height: 28px; padding-left: 8px; padding-right: 8px; spacing: 5px;
                TableSortHeader { width: 32px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "CHAMPION"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                if root.show-base : TableSortHeader { width: 58px; caption: "BASE"; column: 2; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 62px; caption: "MATCHUP"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 56px; caption: "DUO"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 58px; caption: "TOTAL"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 64px; caption: "DELTA"; column: 6; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "No picks on this team yet."; font-family: Theme.body; font-size: 13px; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                height: 38px; background: row-hit.has-hover ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    VerticalLayout { width: 32px; alignment: center; RoleIcon { slot: row.role; width: 24px; height: 24px; } }
                    HorizontalLayout { horizontal-stretch: 1; spacing: 5px;
                        VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: row.pick.icon; } }
                        Label { text: row.pick.name.to-uppercase(); font-size: 15px; }
                    }
                    if root.show-base : Label { width: 58px; text: row.base; horizontal-alignment: right; font-size: 15px; color: Theme.rating(row.base_wr); }
                    Label { width: 62px; text: row.has_matchup ? row.matchup : "—"; horizontal-alignment: right; font-size: 15px; color: row.has_matchup ? Theme.rating(row.matchup_wr) : Theme.muted; }
                    Label { width: 56px; text: row.has_duo ? row.duo : "—"; horizontal-alignment: right; font-size: 15px; color: row.has_duo ? Theme.rating(row.duo_wr) : Theme.muted; }
                    Label { width: 58px; text: row.total; horizontal-alignment: right; font-size: 15px; font-weight: 600; color: Theme.rating(row.total_wr); }
                    Label { width: 64px; text: row.delta; horizontal-alignment: right; font-size: 15px; font-weight: 600; color: row.delta_value > 0.00005 ? Theme.gain : row.delta_value < -0.00005 ? Theme.loss : Theme.muted; }
                }
                row-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.pick); } }
            }
            if root.footer.valid : Rectangle {
                height: 34px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Label { horizontal-stretch: 1; text: root.footer.label; font-size: 12px; font-weight: 700; color: Theme.secondary; }
                    if root.show-base : Label { width: 58px; text: root.footer.base; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: Theme.rating(root.footer.base_wr); }
                    Label { width: 62px; text: root.footer.has_matchup ? root.footer.matchup : "—"; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: root.footer.has_matchup ? Theme.rating(root.footer.matchup_wr) : Theme.muted; }
                    Label { width: 56px; text: root.footer.has_duo ? root.footer.duo : "—"; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: root.footer.has_duo ? Theme.rating(root.footer.duo_wr) : Theme.muted; }
                    Label { width: 58px; text: root.footer.total; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: Theme.rating(root.footer.total_wr); }
                    Label { width: 64px; text: root.footer.delta; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: root.footer.delta_value > 0.00005 ? Theme.gain : root.footer.delta_value < -0.00005 ? Theme.loss : Theme.muted; }
                }
            }
        }
    }
    component ChampionTable inherits Rectangle {
        in property <[ChampionRow]> rows;
        in property <ChampionFooter> footer;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        in property <color> accent: Theme.ally;
        callback inspect(Pick);
        callback decompose(Reading);
        callback sort(int);
        background: Theme.primary; border-radius: 6px;
        Rectangle { y: 0px; height: 2px; background: root.accent; }
        VerticalLayout {
            spacing: 0px;
            HorizontalLayout { height: 28px; padding-left: 8px; padding-right: 8px; spacing: 6px;
                TableSortHeader { width: 32px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "CHAMPION"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 68px; caption: "GAMES"; column: 2; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 72px; caption: "WINRATE"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "No picks on this team yet."; font-family: Theme.body; font-size: 13px; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                height: 38px; background: (id-hit.has-hover || rate-hit.has-hover) ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 6px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 6px;
                            VerticalLayout { width: 32px; alignment: center; RoleIcon { slot: row.role; width: 24px; height: 24px; } }
                            VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: row.pick.icon; } }
                            Label { text: row.pick.name.to-uppercase(); font-size: 15px; }
                        }
                        id-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.pick); } }
                    }
                    Rectangle { width: 146px;
                        HorizontalLayout { spacing: 6px;
                            Label { width: 68px; text: row.games; horizontal-alignment: right; font-size: 14px; color: Theme.muted; }
                            Label { width: 72px; text: row.rate; horizontal-alignment: right; font-size: 15px; color: Theme.rating(row.winrate); }
                        }
                        rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.reading); } }
                    }
                }
            }
            if root.footer.valid : Rectangle {
                height: 34px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 6px;
                    Label { horizontal-stretch: 1; text: root.footer.label; font-size: 12px; font-weight: 700; color: Theme.secondary; }
                    Label { width: 68px; text: root.footer.games; horizontal-alignment: right; font-size: 13px; color: Theme.muted; }
                    Label { width: 72px; text: root.footer.rate; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: Theme.rating(root.footer.winrate); }
                }
            }
        }
    }
    component MatchupTable inherits Rectangle {
        in property <[MatchupRow]> rows;
        in property <MatchupFooter> footer;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        callback inspect(bool, Pick);
        callback decompose(Reading);
        callback sort(int);
        background: Theme.primary; border-radius: 6px;
        VerticalLayout {
            spacing: 0px;
            HorizontalLayout { height: 28px; padding-left: 8px; padding-right: 8px; spacing: 5px;
                TableSortHeader { width: 32px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "ALLY"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 58px; caption: "GAMES"; column: 2; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 64px; caption: "WINRATE"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 34px; caption: "EDGE"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 32px; caption: "ROLE"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "OPPONENT"; column: 6; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 64px; caption: "WINRATE"; column: 7; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "No matchups in this view yet. Add picks on both teams or switch to ALL."; font-family: Theme.body; font-size: 13px; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                height: 38px; background: (ally-hit.has-hover || ally-rate-hit.has-hover || opp-hit.has-hover || opp-rate-hit.has-hover) ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 32px; alignment: center; RoleIcon { slot: row.ally.slot; width: 24px; height: 24px; } }
                            VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: row.ally.icon; } }
                            Label { text: row.ally.name.to-uppercase(); font-size: 15px; }
                        }
                        ally-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(false, row.ally); } }
                    }
                    Rectangle { width: 127px;
                        HorizontalLayout { spacing: 5px;
                            Label { width: 58px; text: row.games; horizontal-alignment: right; font-size: 13px; color: Theme.muted; }
                            Label { width: 64px; text: row.has_sample ? row.ally_rate : "—"; horizontal-alignment: right; font-size: 15px; color: row.has_sample ? Theme.rating(row.ally_wr) : Theme.muted; }
                        }
                        ally-rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.ally-sample); } }
                    }
                    Label { width: 34px; text: row.winner > 0 ? "◀" : row.winner < 0 ? "▶" : "—"; horizontal-alignment: center; color: row.winner > 0 ? Theme.ally : row.winner < 0 ? Theme.opponent : Theme.muted; }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 32px; alignment: center; RoleIcon { slot: row.opponent.slot; width: 24px; height: 24px; } }
                            VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: row.opponent.icon; } }
                            Label { text: row.opponent.name.to-uppercase(); font-size: 15px; }
                        }
                        opp-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(true, row.opponent); } }
                    }
                    Rectangle { width: 64px;
                        Label { text: row.has_sample ? row.opponent_rate : "—"; horizontal-alignment: right; font-size: 15px; color: row.has_sample ? Theme.rating(row.opponent_wr) : Theme.muted; }
                        opp-rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.enemy-sample); } }
                    }
                }
            }
            if root.footer.valid : Rectangle {
                height: 34px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Label { horizontal-stretch: 1; text: root.footer.label; font-size: 12px; font-weight: 700; color: Theme.secondary; }
                    Label { width: 58px; text: root.footer.games; horizontal-alignment: right; font-size: 13px; color: Theme.muted; }
                    Label { width: 64px; text: root.footer.ally_rate; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: Theme.rating(root.footer.ally_wr); }
                    Label { width: 34px; text: root.footer.winner > 0 ? "◀" : root.footer.winner < 0 ? "▶" : "—"; horizontal-alignment: center; color: root.footer.winner > 0 ? Theme.ally : root.footer.winner < 0 ? Theme.opponent : Theme.muted; }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px; }
                    Label { width: 64px; text: root.footer.opponent_rate; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: Theme.rating(root.footer.opponent_wr); }
                }
            }
        }
    }
    component DuoTable inherits Rectangle {
        in property <[DuoRow]> rows;
        in property <DuoFooter> footer;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        in property <color> accent: Theme.ally;
        callback inspect(Pick);
        callback decompose(Reading);
        callback sort(int);
        background: Theme.primary; border-radius: 6px;
        Rectangle { y: 0px; height: 2px; background: root.accent; }
        VerticalLayout {
            spacing: 0px;
            HorizontalLayout { height: 28px; padding-left: 8px; padding-right: 8px; spacing: 5px;
                TableSortHeader { width: 30px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "CHAMPION"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 30px; caption: "ROLE"; column: 2; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "PARTNER"; column: 3; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 58px; caption: "GAMES"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 64px; caption: "WINRATE"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "Pick at least two champions on this team to see duo synergy."; font-family: Theme.body; font-size: 13px; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                height: 38px; background: (first-hit.has-hover || second-hit.has-hover || rate-hit.has-hover) ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 30px; alignment: center; RoleIcon { slot: row.first.slot; width: 24px; height: 24px; } }
                            VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: row.first.icon; } }
                            Label { text: row.first.name.to-uppercase(); font-size: 15px; }
                        }
                        first-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.first); } }
                    }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 30px; alignment: center; RoleIcon { slot: row.second.slot; width: 24px; height: 24px; } }
                            VerticalLayout { alignment: center; Avatar { width: 24px; height: 24px; icon: row.second.icon; } }
                            Label { text: row.second.name.to-uppercase(); font-size: 15px; }
                        }
                        second-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.second); } }
                    }
                    Rectangle { width: 127px;
                        HorizontalLayout { spacing: 5px;
                            Label { width: 58px; text: row.games; horizontal-alignment: right; font-size: 13px; color: Theme.muted; }
                            Label { width: 64px; text: row.has_sample ? row.rate : "—"; horizontal-alignment: right; font-size: 15px; color: row.has_sample ? Theme.rating(row.winrate) : Theme.muted; }
                        }
                        rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.reading); } }
                    }
                }
            }
            if root.footer.valid : Rectangle {
                height: 34px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Label { horizontal-stretch: 1; text: root.footer.label; font-size: 12px; font-weight: 700; color: Theme.secondary; }
                    Label { width: 58px; text: root.footer.games; horizontal-alignment: right; font-size: 13px; color: Theme.muted; }
                    Label { width: 64px; text: root.footer.rate; horizontal-alignment: right; font-size: 14px; font-weight: 700; color: Theme.rating(root.footer.winrate); }
                }
            }
        }
    }
    component ScalingTeam inherits VerticalLayout {
        in property <ScalePoint> point;
        in property <string> team;
        in property <color> accent;
        horizontal-stretch: 1; preferred-width: 0px; alignment: start;
        HorizontalLayout { height: 26px;
            Label { text: root.team; color: root.accent; font-size: 15px; font-weight: 700; }
            Label { horizontal-stretch: 1; horizontal-alignment: right; text: root.point.valid ? root.point.label : "Unavailable"; color: root.point.valid ? root.accent : Theme.muted; font-size: 16px; font-weight: 600; }
        }
        if root.point.roles.length == 0 : Label { height: 24px; text: "No picks"; color: Theme.muted; font-size: 13px; }
        for row[i] in root.point.roles : Rectangle {
            height: 23px; background: mod(i, 2) == 0 ? Theme.background : transparent;
            HorizontalLayout { padding-left: 4px; padding-right: 4px; spacing: 5px;
                VerticalLayout { alignment: center; RoleIcon { slot: row.pick.slot; width: 17px; height: 17px; accessible-label: row.pick.role; } }
                if row.pick.icon.w > 0 : VerticalLayout { alignment: center; Avatar { width: 19px; height: 19px; icon: row.pick.icon; } }
                Label { horizontal-stretch: 1; text: row.pick.name; font-family: Theme.body; font-size: 12px; }
                Label { text: row.effect; color: row.direction > 0 ? Theme.gain : row.direction < 0 ? Theme.loss : Theme.muted; font-size: 14px; font-weight: 600; }
            }
        }
    }
    component ScalingChart inherits FocusScope {
        in property <[ScalePoint]> ally-curve;
        in property <[ScalePoint]> enemy-curve;
        in property <int> scale-span: 5;
        in-out property <int> bucket;
        property <int> hover: -1;
        property <int> shown: hover < 0 ? bucket : hover;
        property <[string]> periods: ["0–20", "20–25", "25–30", "30–35", "35+"];
        accessible-role: slider;
        accessible-label: "Scaling by game length in minutes";
        accessible-value: periods[shown] + " min · Ally " + ally-curve[shown].label + " · Opponent " + enemy-curve[shown].label;
        accessible-action-increment => { root.select(root.bucket + 1); }
        accessible-action-decrement => { root.select(root.bucket - 1); }
        function select(index: int) { root.hover = -1; root.bucket = clamp(index, 0, 4); }
        key-pressed(event) => {
            if event.text == Key.LeftArrow { root.select(root.bucket - 1); }
            else if event.text == Key.RightArrow { root.select(root.bucket + 1); }
            else if event.text == Key.Home { root.select(0); }
            else if event.text == Key.End { root.select(4); }
            else if event.text == Key.Return || event.text == " " { root.select(root.shown); }
            else { return reject; }
            return accept;
        }
        Rectangle { background: Theme.primary; border-radius: 6px; border-width: 1px; border-color: root.has-focus ? Theme.secondary : transparent; }
        HorizontalLayout { x: 12px; y: 4px; height: 22px; width: root.width - 24px;
            Label { text: "SCALING  ·  " + root.periods[root.shown] + " MIN"; font-weight: 700; font-size: 16px; }
            Label { horizontal-stretch: 1; horizontal-alignment: right; color: Theme.muted; font-family: Theme.body; font-size: 11px; text: "Hover to preview · Click or use ← / → to select"; }
        }
        plot := Rectangle {
            x: 88px; y: 34px; width: parent.width - 102px; height: max(50px, parent.height - 290px);
            for period in 5 : Rectangle {
                x: period * plot.width / 5; y: -5px; width: plot.width / 5; height: plot.height + 68px;
                background: root.shown == period ? Theme.surface : transparent;
                if root.bucket == period : Rectangle { y: parent.height - 2px; height: 2px; background: Theme.secondary; }
                TouchArea {
                    mouse-cursor: pointer;
                    changed has-hover => {
                        if self.has-hover { root.hover = period; }
                        else if root.hover == period { root.hover = -1; }
                    }
                    clicked => { root.focus(); root.select(period); }
                }
            }
            for n[i] in [1,0,-1] : Rectangle {
                x: 0px; y: plot.height * i / 2; height: 1px; width: plot.width;
                background: i == 1 ? #777785 : Theme.border;
                Label { x: -85px; y: -10px; height: 20px; width: 72px; horizontal-alignment: right; color: Theme.muted; text: (50 + root.scale-span * n) + "%"; }
            }
            for duration[i] in root.periods : Rectangle {
                x: (i + 0.5) * plot.width / 5; y: 0px; width: 1px; height: plot.height; background: Theme.border;
                Label { width: 86px; x: -43px; y: plot.height + 5px; height: 18px; font-size: 14px; horizontal-alignment: center; text: duration; color: Theme.muted; }
                Label { width: 86px; x: -43px; y: plot.height + 23px; height: 18px; font-size: 14px; horizontal-alignment: center; text: root.ally-curve[i].label; color: Theme.ally; }
                Label { width: 86px; x: -43px; y: plot.height + 41px; height: 18px; font-size: 14px; horizontal-alignment: center; text: root.enemy-curve[i].label; color: Theme.opponent; }
            }
            Curve { points: root.ally-curve; tint: Theme.ally; }
            Curve { points: root.enemy-curve; tint: Theme.opponent; }
            Label { x: -81px; y: plot.height + 23px; height: 18px; font-size: 14px; width: 78px; text: "ALLY"; color: Theme.ally; font-weight: 600; }
            Label { x: -81px; y: plot.height + 41px; height: 18px; font-size: 14px; width: 78px; text: "OPPONENT"; color: Theme.opponent; font-weight: 600; }
        }
        HorizontalLayout { x: 12px; width: root.width - 24px; y: root.height - 190px; height: 141px; spacing: 16px;
            ScalingTeam { team: "ALLY  ·  " + root.periods[root.shown] + " MIN"; accent: Theme.ally; point: root.ally-curve[root.shown]; }
            ScalingTeam { team: "OPPONENT  ·  " + root.periods[root.shown] + " MIN"; accent: Theme.opponent; point: root.enemy-curve[root.shown]; }
        }
        Label { x: 12px; y: root.height - 47px; width: root.width - 24px; height: 44px; wrap: word-wrap; font-family: Theme.body; font-size: 11px; color: Theme.muted;
            text: "50% means no change from each pick’s fixed 30-day role baseline. Effects are percentage points from 50%. Totals combine adjusted ratings, not percentages. Curves show independent trends, not win odds. — = missing data."; }
    }
    component Value inherits Label {
        in property <Metric> metric;
        text: metric.value; font-weight: 700;
        color: metric.direction > 0 ? Theme.gain : metric.direction < 0 ? Theme.loss : Theme.text;
    }
    component AnalysisTab inherits FlatAction {
        in property <color> accent: Theme.secondary;
        background: self.hovered ? Theme.surface : transparent;
        Rectangle { y: parent.height - self.height; height: root.active ? 3px : 1px; background: root.active ? root.accent : Theme.border; }
    }
    component Identity inherits Rectangle {
        in property <Pick> pick;
        HorizontalLayout {
            spacing: 7px;
            VerticalLayout { alignment: center; RoleIcon { slot: root.pick.slot; width: 26px; height: 26px; accessible-label: root.pick.role; } }
            VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: root.pick.icon; } }
            Label { text: root.pick.name.to-uppercase(); }
        }
    }
    component AnalysisColumns inherits HorizontalLayout {
        in property <bool> header;
        in property <int> category;
        in property <bool> opponent;
        in property <Detail> detail;
        spacing: 6px; padding-left: 6px; padding-right: 6px;
        Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
            if root.header : Label { x: 76px; width: parent.width - self.x; text: root.category != 0 ? "CHAMPION" : root.opponent ? "OPPONENT" : "ALLY"; color: Theme.muted; font-size: Theme.small; }
            if !root.header : Identity { pick: root.detail.first; }
        }
        if root.category != 2 : Label { width: 20px; text: root.detail.relation.to-uppercase(); horizontal-alignment: center; color: Theme.muted; }
        if root.category != 2 : Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
            if root.header : Label { x: 76px; width: parent.width - self.x; text: root.category == 1 ? "PARTNER" : root.opponent ? "ALLY" : "OPPONENT"; color: Theme.muted; font-size: Theme.small; }
            if !root.header : Identity { pick: root.detail.second; }
        }
        Label { width: 88px; text: !root.header ? root.detail.games : root.category == 2 ? "PATCH GAMES" : "30-DAY GAMES"; horizontal-alignment: right; font-size: root.header ? Theme.small : Theme.normal; color: Theme.muted; }
        Label { width: 68px; text: root.header ? "WINRATE" : root.detail.impact.rate; horizontal-alignment: right; font-size: root.header ? Theme.small : Theme.heading; color: root.header ? Theme.muted : Theme.rating(root.detail.impact.winrate); }
        if root.header : Label { width: 78px; text: "IMPACT"; horizontal-alignment: right; font-size: Theme.small; color: Theme.muted; }
        if !root.header : Value { width: 78px; metric: root.detail.impact; horizontal-alignment: right; }
    }
    component SortHeader inherits Rectangle {
        in property <string> caption;
        in property <int> column;
        in property <int> active-column: -1;
        in property <bool> descending: true;
        in property <bool> align-right: false;
        in property <bool> align-center: false;
        in property <length> cell-width;
        callback sort(int);
        width: root.cell-width;
        Label {
            x: 0px; y: 0px; height: parent.height;
            width: parent.width - (root.active-column == root.column ? 9px : 0px);
            text: root.caption;
            horizontal-alignment: root.align-right ? right : root.align-center ? center : left;
            font-size: root.cell-width < 50px ? 15px : 18px;
            font-weight: 600;
            color: root.active-column == root.column || hit.has-hover ? Theme.gold : Theme.text;
        }
        if root.active-column == root.column : Label {
            x: parent.width - 9px; y: 0px; width: 9px; height: parent.height;
            text: root.descending ? "▼" : "▲";
            font-size: 8px;
            horizontal-alignment: right;
            color: Theme.text;
        }
        accessible-role: button;
        accessible-label: "Sort by " + root.caption;
        accessible-action-default => { root.sort(root.column); }
        hit := TouchArea { mouse-cursor: pointer; clicked => { root.sort(root.column); } }
    }
    component DraftColumns inherits HorizontalLayout {
        in property <bool> header;
        in property <Row> entry;
        in property <bool> reveal;
        in property <bool> star-hover;
        in property <bool> show-games;
        out property <bool> show-base: root.show-advanced && self.width >= 685px;
        in property <bool> show-advanced: false;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        callback sort(int);
        property <bool> compact: self.width < 740px;
        property <length> number-size: compact ? 19px : 23px;
        spacing: compact ? 5px : 6px;
        Label { width: 34px; horizontal-alignment: center; font-size: 22px;
            text: root.header ? "" : root.entry.favorite ? "★" : "☆";
            opacity: root.entry.favorite || root.reveal ? 1 : 0;
            color: root.entry.favorite || root.star-hover ? Theme.gold : Theme.muted;
            animate opacity, color { duration: Theme.feedback; easing: ease-out; }
        }
        Rectangle { width: 50px;
            if root.header : SortHeader { caption: "ROLE"; column: 1; active-column: root.sort-column; descending: root.sort-descending; align-center: true; cell-width: parent.width; sort(column) => { root.sort(column); } }
            if !root.header : RoleIcon { slot: root.entry.slot; width: 32px; height: 32px; accessible-label: root.entry.pick.role; }
        }
        Rectangle { horizontal-stretch: 1;
            if root.header : Rectangle {
                SortHeader { x: 0px; caption: "CHAMPION"; column: 2; active-column: root.sort-column; descending: root.sort-descending; cell-width: parent.width - 42px; sort(column) => { root.sort(column); } }
                SortHeader { x: parent.width - self.width; caption: "TIER"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; cell-width: 42px; sort(column) => { root.sort(column); } }
            }
            if !root.header : Avatar { x: 0px; width: 36px; height: 36px; icon: root.entry.pick.icon; }
            if !root.header : Rectangle {
                x: 44px; width: parent.width - self.x;
                name := Label { x: 0px; width: min(self.preferred-width, parent.width - 35px);
                    text: root.entry.pick.name.to-uppercase(); font-size: root.compact ? 18px : 21px;
                }
                Label { x: name.width + 6px; width: 29px; text: root.entry.tier;
                    font-size: root.compact ? 21px : 26px; font-weight: 800; font-italic: true;
                    color: root.entry.tier == "S+" ? #ca82ff : root.entry.tier == "S" ? #ff4949 : root.entry.tier == "A" ? #ff994d : root.entry.tier == "B" ? #f5cd4c : root.entry.tier == "C" ? #55d68a : #9797a1;
                }
            }
        }
        if root.show-base && root.header : SortHeader { caption: root.compact ? "BASE" : "CHAMPIONS"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: root.compact ? 58px : 100px; sort(column) => { root.sort(column); } }
        if root.show-base && !root.header : Label { width: root.compact ? 58px : 100px; text: root.entry.champions; horizontal-alignment: right; font-size: root.number-size; color: Theme.rating(root.entry.champions_wr); }
        if root.show-advanced && root.header : SortHeader { caption: root.compact ? "VS" : "MATCHUPS"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: root.compact ? 58px : 94px; sort(column) => { root.sort(column); } }
        if root.show-advanced && !root.header : Label { width: root.compact ? 58px : 94px; text: root.entry.matchups; horizontal-alignment: right; font-size: root.number-size; color: Theme.rating(root.entry.matchups_wr); }
        if root.show-advanced && root.header : SortHeader { caption: "DUOS"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 58px; sort(column) => { root.sort(column); } }
        if root.show-advanced && !root.header : Label { width: 58px; text: root.entry.duos; horizontal-alignment: right; font-size: root.number-size; color: Theme.rating(root.entry.duos_wr); }
        if !root.show-advanced && root.header : SortHeader { caption: "VS"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 76px; sort(column) => { root.sort(column); } }
        if !root.show-advanced && !root.header : PairCell { mark: root.entry.matchup; }
        if !root.show-advanced && root.header : SortHeader { caption: "WITH"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 76px; sort(column) => { root.sort(column); } }
        if !root.show-advanced && !root.header : PairCell { mark: root.entry.duo; }
        if root.show-games && root.header : SortHeader { caption: "GAMES"; column: 6; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 78px; sort(column) => { root.sort(column); } }
        if root.show-games && !root.header : Label { width: 78px; text: root.entry.games; horizontal-alignment: right; color: Theme.muted; font-size: Theme.normal; }
        if root.header : SortHeader { caption: "DELTA"; column: 7; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 70px; sort(column) => { root.sort(column); } }
        if !root.header : Label { width: 70px; text: root.entry.delta; horizontal-alignment: right; color: root.entry.positive ? Theme.gain : Theme.loss; font-size: 17px; }
        if root.header : SortHeader { caption: "WINRATE"; column: 8; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 80px; sort(column) => { root.sort(column); } }
        if !root.header : Label { width: 80px; text: root.entry.rate; horizontal-alignment: right; color: Theme.rating(root.entry.winrate); font-size: root.number-size; }
        Rectangle { width: 34px; }
    }
    component ChampionCard inherits Rectangle {
        in property <Pick> pick;
        in property <int> slot;
        in property <bool> live;
        in property <bool> selected;
        in property <color> accent;
        callback choose();
        callback inspect();
        callback remove();
        callback stats();
        callback lock_role(int);
        callback options();
        property <bool> filled: pick.key != "";
        property <bool> locked: root.pick.pinned && !root.live && root.pick.roles.length == 1;
        out property <bool> show-actions: root.filled && (area.has-hover || build.hovered || remove-button.hovered || more.hovered);
        min-height: 78px; vertical-stretch: 1; clip: true;
        background: selected ? accent.with-alpha(0.15) : area.has-hover || root.show-actions ? Theme.surface : Theme.primary;
        animate background { duration: Theme.feedback; easing: ease-in-out; }
        if root.pick.art.width > 0 : Image {
            source: root.pick.art;
            // Cover at the original CSS background position: center 20%.
            width: parent.width; height: max(parent.height, parent.width * self.source.height / self.source.width);
            y: (parent.height - self.height) * 0.2; image-fit: cover;
        }
        if root.pick.art.width > 0 : Rectangle {
            background: @linear-gradient(180deg, #191919cc 0%, #00000000 50%, #191919cc 100%);
        }
        if root.filled && root.pick.art.width == 0 && root.pick.icon.w > 0 : Avatar {
            x: 8px; y: parent.height - self.height - 6px; width: 34px; height: 34px; icon: root.pick.icon;
        }
        Rectangle { y: 0px; height: 2px; background: root.selected ? root.accent : Theme.border;
            animate background { duration: Theme.feedback; easing: ease-out; }
        }
        Label {
            x: 8px; y: 4px; height: 34px; width: parent.width - (more.visible ? 38px : 16px);
            text: root.filled ? root.pick.name.to-uppercase() : "PICK " + (root.slot + 1);
            font-size: parent.width < 190px ? 21px : 24px;
        }
        area := TouchArea {
            mouse-cursor: pointer;
            clicked => { if root.filled && !root.pick.hovering { root.inspect(); } else { root.choose(); } }
        }
        if root.filled : Rectangle {
            x: parent.width - self.width - 2px; y: parent.height - self.height - 2px;
            width: root.locked ? 42px : min(root.width - 56px, root.pick.roles.length * 32px); height: root.locked ? 40px : 34px;
            HorizontalLayout {
                spacing: 1px;
                for role in root.pick.roles : RoleProbCell {
                    slot: role.slot; active: role.slot == root.pick.slot;
                    label: role.label + (root.pick.roles.length <= 3 && role.label != "—" ? "%" : "");
                    locked: root.locked;
                    press => { root.lock_role(role.slot); }
                }
            }
        }
        if root.live && !root.filled && root.pick.hint-role >= 0 && (root.selected || area.has-hover) : RoleIcon {
            slot: root.pick.hint-role; width: 38px; height: 38px; x: parent.width - self.width - 5px; y: parent.height - self.height - 2px;
        }
        if root.pick.hovering || (root.live && root.pick.pinned) : Label {
            x: 5px; y: 38px; height: 16px; width: 80px;
            horizontal-alignment: left; font-size: 11px;
            text: root.pick.hovering ? "HOVER" : "SET";
            color: root.pick.hovering ? Theme.gold : Theme.text;
        }
        build := FlatAction {
            visible: root.filled; opacity: root.show-actions ? 1 : 0;
            animate opacity { duration: Theme.feedback; easing: ease-out; }
            x: 4px; y: parent.height - 34px; width: 48px; height: 30px;
            caption: "Build"; size: Theme.small; active: true;
            background: #141414e6; border-radius: 4px; press => { root.stats(); }
        }
        remove-button := FlatAction {
            visible: root.filled && !root.live; opacity: root.show-actions ? 1 : 0;
            animate opacity { duration: Theme.feedback; easing: ease-out; }
            x: parent.width - 60px; y: 5px; width: 30px; height: 30px;
            caption: "×"; accessible-label: "Remove " + root.pick.name; size: 22px; active: true;
            background: #141414e6; border-radius: 4px; press => { root.remove(); }
        }
        more := OptionsAction {
            visible: !root.live || (root.filled && !root.pick.hovering);
            x: parent.width - 29px; y: 5px; width: 26px; height: 30px;
            active: true; accessible-label: (root.filled ? root.pick.name : "Pick " + (root.slot + 1)) + " options";
            background: #141414aa; border-radius: 4px; press => { root.options(); }
        }
    }
    component Sidebar inherits Rectangle {
        in property <DamageMix> mix;
        in property <[Pick]> picks;
                in property <[int]> order;
        in property <string> heading;
        in property <string> rate;
        in property <float> winrate;
        property <float> displayed: root.winrate;
        animate displayed { duration: Theme.count-up; easing: ease-in; }
        pure function intermediate-rate(value: float) -> string {
            let hundredths = round(value * 10000);
            return floor(hundredths / 100) + "." + (mod(hundredths, 100) < 10 ? "0" : "") + mod(hundredths, 100);
        }
        in property <color> accent;
        in property <int> selected;
        in property <bool> live;
        callback choose(int);
        callback inspect(Pick);
        callback remove(int);
        callback stats(int);
        callback lock_role(int, int);
        callback options(int, int);
        callback hover(int, bool);
        background: Theme.panel;
        VerticalLayout {
            spacing: 0px;
            Rectangle {
                height: 5px; background: root.mix.legend == "" ? root.accent : #ededf1;
                Rectangle { x: 0px; width: parent.width * root.mix.physical; background: Theme.opponent; }
                Rectangle { x: parent.width * root.mix.physical; width: parent.width * root.mix.magic; background: Theme.ally; }
            }
            VerticalLayout {
                height: 118px; alignment: center;
                Label { text: root.heading; font-size: root.width < 195px ? 32px : 38px; height: 48px; horizontal-alignment: center; }
                Label {
                    // Keep the exact Rust-formatted result at rest, including the loading placeholder.
                    text: root.displayed == root.winrate || root.rate == "—" ? root.rate : root.intermediate-rate(root.displayed);
                    font-size: 40px; height: 48px; color: Theme.rating(root.winrate); horizontal-alignment: center;
                    animate color { duration: 500ms; easing: ease-out; }
                }
                if root.mix.legend != "" : Label { text: root.mix.legend; font-size: 11px; height: 18px; color: #cccdd5; horizontal-alignment: center; }
            }
            for role[i] in root.order : ChampionCard {
                pick: root.picks[role]; slot: i; live: root.live; selected: root.selected == i; accent: root.accent;
                choose => { root.choose(i); } inspect => { root.inspect(self.pick); }
                remove => { root.remove(role); } stats => { root.stats(role); }
                lock_role(target) => { root.lock_role(role, target); }
                options => { root.options(role, i); }
                changed show-actions => { root.hover(role, self.show-actions && !self.pick.hovering); }
            }
        }
        if !root.live : OptionsAction {
            x: parent.width - 26px; y: 6px; width: 26px; height: 32px;
            accessible-label: root.heading + " team options";
            press => { root.options(-1, -1); }
        }
    }
    component Segment inherits FlatAction {
        in property <bool> available: true;
        background: self.active ? Theme.border : self.hovered && available ? Theme.surface : Theme.primary;
        opacity: available ? 1 : 0.35;
        size: 18px;
    }
    component ChampionSearch inherits LineEdit {
        in property <int> focus-request;
        changed focus-request => { self.focus(); self.select-all(); }
    }
    export component DraftWindow inherits Window {
        init => { Palette.color-scheme = ColorScheme.dark; keys.focus(); }
        forward-focus: keys;
        in-out property <int> selected-row: -1;
        property <int> search-request;
        in-out property <bool> shortcuts-open;
        in-out property <bool> faq-open;
        in-out property <bool> options-open;
        in-out property <bool> filters-open;
        property <[int]> game-counts: [1000, 2500, 5000, 7500];
        property <int> filter-index: 3;
        function choose-games(count: int) {
            root.filters-open = false;
            root.min-games = count;
            root.save-settings();
        }
        in property <string> app-version;
        in property <string> updated;
        in property <bool> connected;
        changed analysis => { keys.focus(); }
        property <int> pool-search-request;
        property <bool> restore-search;
        out property <bool> draft-search-focused;
        public function focus-search() { root.search-request += 1; }
        property <int> menu-index;
        function open-settings() {
            root.restore-search = root.draft-search-focused;
            root.settings-open = true;
            keys.focus();
            root.refresh();
        }
        function choose-option(index: int) {
            root.options-open = false;
            if index < root.sites.length { root.site-index = index; root.save-settings(); }
            else if index == root.sites.length { root.faq-open = true; keys.focus(); }
            else if index == root.sites.length + 1 { root.open-link("mailto:vigovlugt+draftgap@gmail.com"); }
            else if index == root.sites.length + 2 { root.open-link("https://leagueofitems.com"); }
            else if index == root.sites.length + 3 { root.open-link("https://www.buymeacoffee.com/vigovlugt"); }
            else { root.shortcuts-open = true; keys.focus(); }
        }
        function close-settings() {
            // A settings change may reorder or remove the highlighted suggestion.
            let previous = root.selected-row;
            let key = previous >= 0 && previous < root.rows.length ? root.rows[previous].key : "";
            let slot = key != "" ? root.rows[previous].slot : -1;
            root.settings-open = false;
            keys.focus();
            root.refresh();
            if previous >= 0 && previous < root.rows.length && root.rows[previous].key == key && root.rows[previous].slot == slot { root.selected-row = previous; }
            if root.restore-search && !root.analysis { root.search-request += 1; }
        }
        title: "DraftGap+  •  Draft"; background: Theme.background;
                default-font-family: Theme.display;
                default-font-size: Theme.normal;
        preferred-width: 1220px; preferred-height: 790px; min-width: 980px; min-height: 635px;
        in property <[Row]> rows;
        in-out property <string> hover-note;
        callback load-hints(bool, Row) -> [HoverHint];
        in-out property <int> hint-index: -1;
        out property <bool> waiting-for-movement;
        property <length> hint-x: -1px;
        property <length> hint-y: -1px;
        property <[HoverHint]> hints;
        public function suppress-hints() {
            root.hint-index = -1; root.waiting-for-movement = true; root.hover-note = "";
        }
        function point-at(index: int, px: length, py: length, include-base: bool) {
            if root.report-open || root.reading-open || (root.waiting-for-movement && abs(px - root.hint-x) < 0.1px && abs(py - root.hint-y) < 0.1px) { return; }
            root.waiting-for-movement = false;
            root.hint-x = px; root.hint-y = py;
            if root.hint-index != index && index >= 0 && index < root.rows.length {
                let row = root.rows[index];
                root.hints = root.load-hints(root.opponent, row);
                root.hint-index = index;
                root.hover-note = row.pick.name + (row.unavailable ? " · Not pickable" : "") + (row.banned ? " · Banned" : "") + " · " + row.games + " games · Δ " + row.delta
                    + (include-base ? " · Base " + row.champions : "")
                    + (row.duo.name == "" ? "" : " · With " + row.duo.name + " " + row.duo.exact)
                    + (row.matchup.name == "" ? "" : " · Vs " + row.matchup.name + " " + row.matchup.exact);
            }
        }
        callback load-report(bool, Pick, bool, Pick) -> Report;
        out property <bool> report-open;
        out property <bool> reading-open;
        out property <Pick> report-pick;
        out property <bool> report-enemy;
        out property <Pick> trial-pick;
        out property <bool> trial-enemy;
        property <bool> report-search;
        out property <Report> report;
        out property <Reading> reading;
        function begin-modal() {
            if !root.report-open && !root.reading-open {
                root.report-search = root.draft-search-focused || (root.card-menu && root.restore-search);
                root.hint-index = -1; root.hover-note = ""; keys.focus();
            }
        }
        public function decompose(sample: Reading) {
            root.begin-modal(); root.reading = sample; root.reading-open = true;
        }
        function follow(enemy: bool, pick: Pick) {
            root.report-pick = pick; root.report-enemy = enemy;
            root.report = root.load-report(enemy, pick, root.trial-enemy, root.trial-pick);
            root.report-open = true;
        }
        public function refresh-report(enemy: bool, pick: Pick, updated: Report) {
            if !root.report-open { return; }
            root.report-enemy = enemy;
            root.report-pick = pick;
            root.report = updated;
        }
        public function close-reading() {
            root.reading-open = false;
        }
        public function inspect(enemy: bool, pick: Pick, trial: bool) {
            root.begin-modal();
            root.trial-enemy = trial ? enemy : root.opponent;
            root.trial-pick = trial ? pick : root.preview-key != "" ? root.focused-pick : { key: "" };
            root.follow(enemy, pick);
        }
        public function close-reports() {
            if !root.report-open && !root.reading-open { return; }
            root.reading-open = false; root.report-open = false;
            if root.report-search && !root.analysis { root.focus-search(); } else { keys.focus(); }
        }
        function dismiss() {
            if root.reading-open && root.report-open { root.reading-open = false; }
            else { root.close-reports(); }
        }
        in property <[ScalePoint]> ally-curve;
        in property <[ScalePoint]> enemy-curve;
        in-out property <int> scale-bucket: 2;
        in property <int> scale-span: 5;
        in property <DamageMix> ally-mix;
        in property <DamageMix> enemy-mix;
        in property <[Metric]> metrics;
        in property <[Detail]> details;
        in property <[Insight]> insights;
        in property <[Metric]> ally-summary;
        in property <[Metric]> enemy-summary;
        in property <[ContributionRow]> ally-contributions;
        in property <[ContributionRow]> enemy-contributions;
        in property <ContributionFooter> ally-contrib-footer;
        in property <ContributionFooter> enemy-contrib-footer;
        in property <[ChampionRow]> ally-champions;
        in property <[ChampionRow]> enemy-champions;
        in property <ChampionFooter> ally-champ-footer;
        in property <ChampionFooter> enemy-champ-footer;
        in property <[MatchupRow]> matchups;
        in property <MatchupFooter> matchup-footer;
        in property <[DuoRow]> ally-duos;
        in property <[DuoRow]> enemy-duos;
        in property <DuoFooter> ally-duo-footer;
        in property <DuoFooter> enemy-duo-footer;
        in property <[int]> overview-sort-col: [-1, -1, -1, -1, -1, -1, -1];
        in property <[bool]> overview-sort-desc: [false, false, false, false, false, false, false];
        callback sort-overview(int, int);
        in-out property <length> overview-scroll-y;
        in property <[Insight]> insights-good;
        in property <[Insight]> insights-bad;
        in property <int> dodge-state;
        in property <string> dodge-title;
        in property <string> dodge-message;
        in-out property <bool> analyze-hovers: false;
        in-out property <bool> auto-minimize;
        in-out property <bool> disable-lcu;
        in property <bool> game-minimized;
        in property <bool> windows-desktop;
        in-out property <bool> startup-enabled;
        in property <bool> startup-busy;
        in property <string> startup-error;
        callback set-startup(bool);
        in-out property <bool> settings-open;
        in-out property <bool> pool-only;
        in-out property <int> unavailable-mode;
        in-out property <int> ban-placement;
        in-out property <bool> favorites-first;
        in-out property <bool> show-advanced-winrates: true;
        in-out property <bool> ignore-winrates;
        in-out property <int> risk: 2;
        in-out property <int> min-games: 7500;
        in-out property <int> site-index;
        in-out property <int> pool-role: 2;
        in-out property <string> pool-search;
        in property <[PoolEntry]> roster;
        in property <string> save-error;
        in property <int> pool-count;
        in property <int> import-count;
        in-out property <bool> offer-import;
        in-out property <int> imported-count;
        function dismiss-import() { root.offer-import = false; root.imported-count = 0; }
        callback save-settings();
        callback import-favorites();
        callback open-link(string);
        callback favorite(string,int);
        in property <string> preview-title;
        in-out property <bool> analysis;
        in-out property <string> focus-key;
        in property <int> focus-role: -1;
        in property <Pick> focused-pick;
        in property <bool> role-edits;
        callback move-role(int);
        callback lock_role(bool, int, int);
        callback hint-role(bool, int, int);
        function inspect-pick(enemy: bool, key: string) {
            if !root.ready { return; }
            root.settings-open = false; root.analysis = true; root.opponent = enemy;
            root.preview-key = ""; root.focus-key = key;
            root.category = 5; root.refresh();
        }
        in-out property <string> preview-key;
        in-out property <int> preview-slot: -1;
        in-out property <int> category: 0;
        in-out property <bool> head-to-head: true;
        property <color> team-color: root.opponent ? Theme.opponent : Theme.ally;
        function show-category(index: int) {
            if index == -1 { root.focus-key = ""; root.preview-key = ""; }
            root.category = index; root.refresh();
        }
        function sort-by(column: int) {
            if root.sort-column != column {
                root.sort-column = column;
                root.sort-descending = column >= 3;
            } else if root.sort-descending == (column >= 3) {
                root.sort-descending = !root.sort-descending;
            } else {
                root.sort-column = -1;
            }
            root.refresh();
        }
        function show-preview(row: Row) {
            root.focus-key = ""; root.preview-key = row.key; root.preview-slot = row.slot;
            root.analysis = true; root.category = 5; root.refresh();
        }
        in property <bool> team-full;
        in property <bool> draft-full;
        in property <[Pick]> allies;
                in property <[int]> ally-order: [0,1,2,3,4];
                in property <[int]> enemy-order: [0,1,2,3,4];
                in-out property <int> manual-position: 0;
                in-out property <bool> manual-opponent;
                in-out property <int> live-position: -1;
                in-out property <bool> live-opponent;
                property <bool> selected-enemy: live ? live-opponent : manual-opponent;
                property <int> selected-position: live ? live-position : manual-position;
        in property <[Pick]> enemies;
        in property <[string]> sites;
        in property <float> ally-winrate: 0.5;
        in property <float> enemy-winrate: 0.5;
        in property <string> ally-rate: "—";
        in property <string> enemy-rate: "—";
        in property <string> connection: "Looking for League…";
        in property <string> patch;
        in property <bool> live;
        in property <bool> failed;
        in property <bool> ready;
        in property <string> notice: "Loading current patch and 30-day draft data…";
        in-out property <bool> opponent;
        in-out property <int> filter: -1;
        in-out property <int> sort-column: -1;
        in-out property <bool> sort-descending: true;
        in-out property <string> query;
        out property <string> provider: root.sites[root.site-index];
        callback received();
        callback retry();
        callback refresh();
        callback assign(string,int);
        callback remove(bool,int);
        callback reset();
        callback reset-team(bool);
        in-out property <bool> card-menu;
        property <bool> hovered-enemy;
        property <int> hovered-role: -1;
        function hover-card(enemy: bool, role: int, entered: bool) {
            if entered { root.hovered-enemy = enemy; root.hovered-role = role; }
            else if root.hovered-enemy == enemy && root.hovered-role == role { root.hovered-role = -1; }
        }
        property <bool> menu-enemy;
        property <int> menu-role;
        property <int> menu-position;
        property <bool> menu-filled: root.menu-role >= 0 && root.menu-pick.key != "";
        property <Pick> menu-pick: root.menu-enemy ? root.enemies[max(0, root.menu-role)] : root.allies[max(0, root.menu-role)];
        function open-card-menu(enemy: bool, role: int, position: int) {
            root.restore-search = root.draft-search-focused;
            root.menu-enemy = enemy; root.menu-role = role; root.menu-position = position;
            root.card-menu = true; keys.focus();
        }
        callback stats(bool,int);
        function select-side(enemy: bool, slot: int) {
            root.focus-key = ""; root.preview-key = ""; root.analysis = false; root.settings-open = false;
            root.opponent = enemy;
            root.filter = -1;
            if root.live {
                root.live-opponent = enemy; root.live-position = slot;
                if slot >= 0 {
                    let role = enemy ? root.enemy-order[slot] : root.ally-order[slot];
                    let pick = enemy ? root.enemies[role] : root.allies[role];
                    root.filter = pick.hint-role;
                }
            } else { root.manual-opponent = enemy; root.manual-position = slot; }
            root.query = ""; root.pool-only = false; root.refresh();
        }
        function navigate(event: KeyEvent) -> EventResult {
            if root.analysis || root.settings-open || !root.ready || event.modifiers.shift { return reject; }
            if event.text == Key.DownArrow || event.text == Key.UpArrow || event.text == "j" || event.text == "k" {
                if root.rows.length > 0 {
                    keys.focus();
                    root.selected-row = root.selected-row < 0 ? 0 : clamp(root.selected-row + (event.text == Key.UpArrow || event.text == "k" ? -1 : 1), 0, root.rows.length - 1);
                }
            } else if event.text == Key.Return {
                if !event.repeat && root.rows.length > 0 {
                    keys.focus();
                    if root.selected-row < 0 || root.selected-row >= root.rows.length { root.selected-row = 0; }
                    else if root.live { root.show-preview(root.rows[root.selected-row]); }
                    else { root.assign(root.rows[root.selected-row].key, root.rows[root.selected-row].slot); }
                }
            } else if event.text == Key.LeftArrow || event.text == "h" { root.select-side(false, -1); }
            else if event.text == Key.RightArrow || event.text == "l" { root.select-side(true, -1); }
            else { return reject; }
            return accept;
        }
        function switch-view(analysis: bool) {
            root.settings-open = false; root.analysis = analysis;
            root.focus-key = ""; root.preview-key = "";
            if analysis { root.category = -1; }
            else { root.opponent = root.selected-enemy; }
            keys.focus(); root.refresh();
        }
        function shortcut(event: KeyEvent) -> EventResult {
            if root.report-open || root.reading-open {
                if event.text == Key.Escape && !event.repeat { root.dismiss(); }
                return accept;
            }
            if event.modifiers.alt || event.modifiers.meta { return reject; }
            let role = root.card-menu ? root.menu-role : root.hovered-role;
            let enemy = root.card-menu ? root.menu-enemy : root.hovered-enemy;
            if role >= 0 && (!root.card-menu || root.menu-filled) && !event.modifiers.control && !event.repeat && (root.card-menu ||
                (!root.draft-search-focused && !root.settings-open && !root.filters-open && !root.options-open && !root.shortcuts-open && !root.faq-open)) {
                if event.text == "b" { root.card-menu = false; root.stats(enemy, role); return accept; }
                if event.text == "f" { root.inspect(enemy, enemy ? root.enemies[role] : root.allies[role], false); root.card-menu = false; return accept; }
                if !root.live && (event.text == "r" || event.text == Key.Delete || event.text == Key.Backspace) {
                    root.card-menu = false; root.remove(enemy, role); return accept;
                }
            }
            if root.card-menu {
                if event.text == Key.Escape { root.card-menu = false; }
                return accept;
            }
            if root.filters-open {
                if event.text == Key.Escape { root.filters-open = false; }
                else if event.text == Key.RightArrow || event.text == Key.Tab { root.filter-index = mod(root.filter-index + 1, 4); }
                else if event.text == Key.LeftArrow { root.filter-index = mod(root.filter-index + 3, 4); }
                else if event.text == Key.Return && !event.repeat { root.choose-games(root.game-counts[root.filter-index]); }
                return accept;
            }
            if event.text == Key.F1 {
                if !event.repeat { root.options-open = false; root.faq-open = false; root.shortcuts-open = !root.shortcuts-open; keys.focus(); }
                return accept;
            }
            if event.text == Key.F10 && !root.settings-open && !root.shortcuts-open && !root.faq-open {
                if !event.repeat { root.menu-index = root.site-index; root.options-open = !root.options-open; keys.focus(); }
                return accept;
            }
            if root.options-open {
                if event.text == Key.Escape { root.options-open = false; }
                else if event.text == Key.DownArrow { root.menu-index = mod(root.menu-index + 1, root.sites.length + 5); }
                else if event.text == Key.UpArrow { root.menu-index = mod(root.menu-index + root.sites.length + 4, root.sites.length + 5); }
                else if event.text == Key.Return && !event.repeat { root.choose-option(root.menu-index); }
                return accept;
            }
            if root.shortcuts-open {
                if event.text == Key.Escape { root.shortcuts-open = false; }
                return accept;
            }
            if root.faq-open {
                if event.text == Key.Escape { root.faq-open = false; }
                return accept;
            }
            if event.text == Key.Escape {
                if event.repeat { return accept; }
                keys.focus();
                if root.settings-open && root.pool-search != "" { root.pool-search = ""; }
                else if root.settings-open { root.close-settings(); return accept; }
                else if root.analysis { root.switch-view(false); return accept; }
                else if root.query != "" { root.query = ""; }
                else if root.selected-row >= 0 { root.selected-row = -1; }
                else { root.filter = -1; }
                root.refresh();
                return accept;
            }
            if root.draft-search-focused && !event.modifiers.control && !event.modifiers.shift && !root.analysis && !root.settings-open && root.ready
                && (event.text == Key.UpArrow || event.text == Key.DownArrow || event.text == Key.Return) {
                // Entering from search must not activate a previously focused row.
                root.selected-row = -1;
                return root.navigate(event);
            }
            if !event.modifiers.control || event.repeat { return reject; }
            if event.text == "," && !root.settings-open { root.open-settings(); return accept; }
            if !event.modifiers.shift && (event.text == "f" || event.text == "k") && (!root.analysis || root.settings-open) {
                if root.settings-open { root.pool-search-request += 1; }
                else { root.search-request += 1; }
                return accept;
            }
            if root.analysis || root.settings-open || !root.ready { return reject; }
            if event.modifiers.shift {
                if !root.live && (event.text == "R" || event.text == "r") { root.reset(); return accept; }
                return reject;
            }
            if event.text == Key.Return && root.rows.length > 0 {
                root.show-preview(root.rows[clamp(root.selected-row, 0, root.rows.length - 1)]);
            } else if event.text == "d" && root.selected-row >= 0 && root.selected-row < root.rows.length {
                root.favorite(root.rows[root.selected-row].key, root.rows[root.selected-row].slot);
            } else if event.text == "0" || event.text == "1" || event.text == "2" || event.text == "3" || event.text == "4" || event.text == "5" {
                root.filter = event.text.to-float() - 1;
                root.refresh();
            } else { return reject; }
            return accept;
        }
        keys := FocusScope {
            width: root.width; height: root.height;
            capture-key-pressed(event) => { root.shortcut(event) }
            key-pressed(event) => {
                if !self.has-focus || event.modifiers.control || event.modifiers.alt || event.modifiers.meta { return reject; }
                return root.navigate(event);
            }
        VerticalLayout {
            x: 0px; y: 0px; width: root.width; height: root.height;
            Rectangle {
                height: 62px; background: Theme.primary;
                Rectangle { y: parent.height - 2px; height: 2px; background: Theme.border; }
                HorizontalLayout {
                    padding-left: 8px; padding-right: 6px; padding-bottom: 2px; spacing: 8px;
                    Label { text: "DRAFTGAP+"; font-weight: 700; font-size: 48px; letter-spacing: 1px; width: 238px; }
                    VerticalLayout { width: 112px; padding-top: 23px;
                        Label { text: root.app-version; color: #858585; font-size: Theme.heading; }
                    }
                    VerticalLayout {
                        horizontal-stretch: 1; alignment: center; padding-right: 8px;
                        Label { text: root.patch.to-uppercase(); font-size: 12px; color: Theme.muted; horizontal-alignment: right; }
                        if root.updated != "" : Label { text: root.updated.to-uppercase(); font-size: 12px; color: Theme.muted; horizontal-alignment: right; }
                    }
                    VerticalLayout { alignment: center;
                        Rectangle {
                            width: root.connection == "Not connected" ? 140px : 156px; height: 30px; border-radius: 15px;
                            background: root.connected ? Theme.text : status-help.has-hover ? Theme.border : Theme.surface;
                            Label { x: 0px; width: parent.width - (status-help.enabled ? 17px : 0px);
                                text: root.connection.to-uppercase(); horizontal-alignment: center;
                                color: root.connected ? Theme.surface : Theme.text;
                                font-weight: 600; font-size: Theme.small; }
                            if status-help.enabled : Rectangle {
                                x: parent.width - 24px; width: 16px; height: 16px; border-radius: 8px; background: Theme.muted;
                                Label { text: "?"; color: Theme.primary; horizontal-alignment: center; font-size: 12px; font-weight: 700; }
                            }
                            status-help := TouchArea { enabled: root.connection == "Not connected"; mouse-cursor: help; }
                        }
                    }
                    gear := FlatAction {
                        width: 38px; accessible-label: "Settings"; active: root.settings-open;
                        press => { root.open-settings(); }
                        Path {
                            width: 26px; height: 26px; viewbox-width: 24; viewbox-height: 24;
                            stroke: gear.ink; stroke-width: 1.8px;
                            commands: "M10 2 H14 L15 5 L17 6 L20 5 L22 9 L19.5 11 V13 L22 15 L20 19 L17 18 L15 19 L14 22 H10 L9 19 L7 18 L4 19 L2 15 L4.5 13 V11 L2 9 L4 5 L7 6 L9 5 Z";
                        }
                        Rectangle { width: 9px; height: 9px; border-radius: 5px; border-width: 2px; border-color: gear.ink; }
                    }
                    more := OptionsAction {
                        width: 32px; accessible-label: "Options"; active: root.options-open;
                        press => { root.menu-index = root.site-index; root.options-open = true; keys.focus(); };
                    }
                }
            }
            HorizontalLayout {
                spacing: 1px;
                Sidebar {
                    width: root.width / 6; heading: "ALLY"; rate: root.ally-rate; winrate: root.ally-winrate; accent: Theme.ally;
                    picks: root.allies; order: root.ally-order; mix: root.ally-mix; live: root.live;
                                        selected: root.selected-enemy ? -1 : root.selected-position;
                    inspect(pick) => {root.inspect(false,pick,false);}
                    choose(i) => { root.select-side(false,i); } remove(i) => { root.remove(false,i); } stats(i) => {root.stats(false,i);}
                    lock_role(slot, target) => { root.lock_role(false, slot, target); }
                    options(role, position) => { root.open-card-menu(false, role, position); }
                    hover(role, entered) => { root.hover-card(false, role, entered); }
                }
                VerticalLayout {
                    horizontal-stretch: 4; padding-left: 15px; padding-right: 15px; spacing: 10px;
                    Rectangle {
                        height: 49px;
                        Rectangle { x: -15px; width: parent.width + 30px; background: Theme.primary;
                            Rectangle { y: parent.height - 1px; height: 1px; background: Theme.border; }
                        }
                        HorizontalLayout {
                            spacing: 12px;
                            FlatAction { width: 62px; caption: "DRAFT"; active: !root.analysis;
                                press => { root.switch-view(false); } }
                            if root.ready : FlatAction { width: 132px; caption: "DRAFT ANALYSIS"; active: root.analysis;
                                press => { root.switch-view(true); } }
                            Label {
                                text: !root.ready || root.analysis ? "" : root.selected-row >= 0 ? (root.live ? "Enter: Preview" : "Enter: Pick · Ctrl+Enter: Preview") + " · Ctrl+D: Star" : root.hover-note != "" ? root.hover-note : root.rows.length + (root.rows.length == 1 ? " recommendation" : " recommendations");
                                font-size: root.hover-note == "" && root.selected-row < 0 ? Theme.small : 13px;
                                color: Theme.muted; horizontal-alignment: right;
                            }
                            if !root.live : FlatAction { width: 90px; caption: "RESET DRAFT"; size: Theme.small; press => { root.reset(); } }
                        }
                    }
                    if root.save-error != "" : Label { text: root.save-error; color: #ff907d; height: 24px; }
                    if root.analysis : VerticalLayout {
                        spacing: 6px; vertical-stretch: 1;
                        if root.category >= 0 : HorizontalLayout {
                            height: 34px; spacing: 7px;
                            if root.focus-key != "" || root.preview-key != "" : Avatar { width: 34px; height: 34px; icon: root.focused-pick.icon; }
                            Label { text: root.focus-key != "" ? root.focused-pick.name.to-uppercase() + " · " + root.focused-pick.role : root.preview-title == "" ? "CURRENT DRAFT" : root.preview-title.to-uppercase(); font-weight: 600; font-size: Theme.heading; }
                            if root.focus-key != "" : Chip { width: 100px; caption: "Team view"; press => {root.focus-key = ""; root.refresh();} }
                            if root.preview-title != "" : Chip { caption: "Clear preview"; width: 112px; press => {root.preview-key = ""; root.refresh();} }
                            for side[i] in ["ALLY", "OPPONENT"] : AnalysisTab {
                                width: 90px; caption: side; active: root.opponent == (i == 1); accent: i == 0 ? Theme.ally : Theme.opponent;
                                press => { if self.active { return; } root.opponent = i == 1; root.focus-key = ""; root.preview-key = ""; root.refresh(); }
                            }
                        }
                        if root.category >= 0 && root.focus-key != "" : HorizontalLayout {
                            height: 32px; spacing: 5px;
                            Label { width: 75px; text: "Set role"; color: Theme.muted; }
                            for role[i] in ["Top", "Jungle", "Mid", "ADC", "Support"] : Chip {
                                caption: role; active: root.focus-role == i; press => {root.move-role(i);}
                            }
                            if root.live && root.role-edits : Chip { caption: "Reset roles"; width: 105px; press => {root.move-role(-1);} }
                        }
                        if root.category >= 0 && root.focus-key != "" : Label { height: 19px; font-size: 12px; color: Theme.muted;
                            text: root.live ? "Local only · Choosing a filled role swaps picks. Reset roles restores this team’s assignments." : "Choose a role to move this pick. Choosing a filled role swaps the two champions.";
                        }
                        if root.category >= 0 : HorizontalLayout {
                            height: 80px; spacing: 5px;
                            for metric[i] in root.metrics : Rectangle {
                                property <int> target: i == 0 ? 2 : i == 1 ? 0 : 1;
                                preferred-width: 0px; horizontal-stretch: 1;
                                background: i == 3 ? root.team-color.with-alpha(0.12) : summary-hit.has-hover ? Theme.surface : Theme.primary;
                                VerticalLayout { alignment: center; spacing: 2px;
                                    Label { text: metric.title.to-uppercase(); horizontal-alignment: center; color: Theme.muted; font-size: Theme.normal; }
                                    Label { text: metric.rate == "" ? metric.value : metric.rate; horizontal-alignment: center; font-size: 28px; font-weight: 600;
                                        color: metric.rate == "" ? Theme.muted : Theme.rating(metric.winrate); }
                                }
                                summary-hit := TouchArea { enabled: i < 3; mouse-cursor: pointer;
                                    accessible-role: button; accessible-label: metric.title + " · " + metric.value;
                                    accessible-action-default => { if i < 3 { root.show-category(parent.target); } }
                                    clicked => { root.show-category(parent.target); }
                                }
                            }
                        }
                        HorizontalLayout { height: 36px;
                            if root.focus-key != "" || root.preview-key != "" : AnalysisTab {
                                caption: "PICK GUIDE"; active: root.category == 5; accent: root.team-color;
                                press => {root.show-category(5);}
                            }
                            for title[i] in ["MATCHUPS", "DUOS", "CHAMPIONS", "INSIGHTS", "SCALING"] : AnalysisTab {
                                caption: root.focus-key != "" && i == 2 ? "BASE STRENGTH" : title;
                                size: root.width < 1140px ? Theme.small : Theme.normal;
                                active: root.category == i; accent: root.team-color; press => {root.show-category(i);}
                            }
                            AnalysisTab {
                                caption: "OVERVIEW";
                                size: root.width < 1140px ? Theme.small : Theme.normal;
                                active: root.category == -1; accent: Theme.secondary; press => {root.show-category(-1);}
                            }
                        }
                        if root.category == -1 : overview-scroll := ScrollView {
                            vertical-stretch: 1;
                            content-y <=> root.overview-scroll-y;
                            property <length> avail-width: root.width * 4 / 6 - 44px;
                            property <bool> pair-contributions: avail-width >= (root.ignore-winrates ? 860px : 980px);
                            property <bool> pair-champions: avail-width >= 660px;
                            property <bool> pair-duos: avail-width >= 850px;
                            function jump-to(section: int) {
                                let target = section == 0 ? contributions-section.y
                                    : section == 1 ? champions-section.y
                                    : section == 2 ? matchups-section.y
                                    : duos-section.y;
                                let max-scroll = max(0px, overview-content.height - overview-scroll.visible-height);
                                root.overview-scroll-y = -clamp(target, 0px, max-scroll);
                            }
                            overview-content := VerticalLayout {
                                spacing: 8px;
                                padding-right: 4px;
                                Rectangle {
                                    height: 48px; border-radius: 6px; border-width: 2px;
                                    border-color: root.dodge-state == 2 ? Theme.opponent : root.dodge-state == 1 ? #d6a24f : root.dodge-state == 3 ? Theme.gain : Theme.border;
                                    background: root.dodge-state == 2 ? Theme.opponent.with-alpha(0.16) : root.dodge-state == 1 ? #d6a24f.with-alpha(0.12) : root.dodge-state == 3 ? Theme.gain.with-alpha(0.12) : Theme.primary;
                                    VerticalLayout { padding-left: 12px; padding-right: 12px; alignment: center; spacing: 1px;
                                        Label {
                                            text: root.dodge-title.to-uppercase();
                                            horizontal-alignment: center; font-size: root.width < 1140px ? 16px : 18px; font-weight: 700; font-italic: true;
                                            color: root.dodge-state == 2 ? Theme.loss : root.dodge-state == 1 ? #f0c26f : root.dodge-state == 3 ? Theme.gain : Theme.text;
                                        }
                                        if root.dodge-message != "" : Label {
                                            text: root.dodge-message;
                                            horizontal-alignment: center; font-family: Theme.body; font-size: 12px; color: Theme.text;
                                        }
                                    }
                                }
                                HorizontalLayout { height: 68px; spacing: 6px;
                                    for metric[i] in root.ally-summary : OverviewMetricCard {
                                        metric: metric; kind: i; team-label: "ALLY"; accent: Theme.ally;
                                        jump(section) => { overview-scroll.jump-to(section); }
                                    }
                                }
                                HorizontalLayout { height: 68px; spacing: 6px;
                                    for metric[i] in root.enemy-summary : OverviewMetricCard {
                                        metric: metric; kind: i; team-label: "OPPONENT"; accent: Theme.opponent;
                                        jump(section) => { overview-scroll.jump-to(section); }
                                    }
                                }
                                VerticalLayout {
                                    spacing: 5px;
                                    HorizontalLayout { height: 24px; spacing: 8px;
                                        Label { text: "KEY INSIGHTS"; font-size: 18px; font-weight: 600; }
                                        Label { horizontal-stretch: 1; text: "Advantages & neutral scaling (left) · Risks (right) · ≥1 pp pair, ≥60% damage, ≥8 pp scaling"; font-family: Theme.body; font-size: 11px; color: Theme.muted; horizontal-alignment: right; }
                                    }
                                    if root.insights-good.length == 0 && root.insights-bad.length == 0 : Rectangle {
                                        height: 36px; background: Theme.primary; border-radius: 5px;
                                        Label { x: 12px; width: parent.width - 24px; text: "No major composition skews, scaling swings, or ≥1 pp lane/bot outliers yet."; font-family: Theme.body; font-size: 12px; color: Theme.muted; }
                                    }
                                    if root.insights-good.length > 0 || root.insights-bad.length > 0 : HorizontalLayout {
                                        spacing: 8px;
                                        if root.insights-good.length > 0 : VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            for item in root.insights-good : InsightCard { item: item; compact: true; inspect(enemy, pick) => { root.inspect(enemy, pick, false); } }
                                        }
                                        if root.insights-bad.length > 0 : VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            for item in root.insights-bad : InsightCard { item: item; compact: true; inspect(enemy, pick) => { root.inspect(enemy, pick, false); } }
                                        }
                                    }
                                }
                                contributions-section := VerticalLayout {
                                    spacing: 6px;
                                    Label {
                                        text: root.ignore-winrates
                                            ? "Base winrates are off · Matchup = pick’s normalized matchups · Duo = half of each normalized duo in rating space · Total = Matchup + Duo (differs from full-team winrate) · Delta = Total vs 50%."
                                            : "Base = patch strength · Matchup = pick’s normalized matchups · Duo = half of each normalized duo in rating space · Total = Base + Matchup + Duo (differs from Champion Report’s full duo & full-team winrate) · Delta = Total vs 50%.";
                                        font-family: Theme.body; font-size: 11px; color: Theme.muted; wrap: word-wrap;
                                    }
                                    if overview-scroll.pair-contributions : HorizontalLayout {
                                        spacing: 10px;
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "ALLY OVERVIEW"; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                            ContributionTable { inspect(pick) => {root.inspect(false,pick,false);} sort(c) => {root.sort-overview(0, c);} sort-column: root.overview-sort-col[0]; sort-descending: root.overview-sort-desc[0]; rows: root.ally-contributions; footer: root.ally-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.ally; }
                                        }
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "OPPONENT OVERVIEW"; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                            ContributionTable { inspect(pick) => {root.inspect(true,pick,false);} sort(c) => {root.sort-overview(1, c);} sort-column: root.overview-sort-col[1]; sort-descending: root.overview-sort-desc[1]; rows: root.enemy-contributions; footer: root.enemy-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.opponent; }
                                        }
                                    }
                                    if !overview-scroll.pair-contributions : VerticalLayout {
                                        spacing: 8px;
                                        Label { text: "ALLY OVERVIEW"; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                        ContributionTable { inspect(pick) => {root.inspect(false,pick,false);} sort(c) => {root.sort-overview(0, c);} sort-column: root.overview-sort-col[0]; sort-descending: root.overview-sort-desc[0]; rows: root.ally-contributions; footer: root.ally-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.ally; }
                                        Label { text: "OPPONENT OVERVIEW"; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                        ContributionTable { inspect(pick) => {root.inspect(true,pick,false);} sort(c) => {root.sort-overview(1, c);} sort-column: root.overview-sort-col[1]; sort-descending: root.overview-sort-desc[1]; rows: root.enemy-contributions; footer: root.enemy-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.opponent; }
                                    }
                                }
                                champions-section := VerticalLayout {
                                    spacing: 6px;
                                    if !root.ignore-winrates : VerticalLayout {
                                        spacing: 6px;
                                        Label {
                                            text: "Adjusted patch base winrates (risk-weighted against 30-day baseline). Footer aggregates individual ratings in rating space. Click a champion to inspect, or a winrate for the observed sample.";
                                            font-family: Theme.body; font-size: 11px; color: Theme.muted; wrap: word-wrap;
                                        }
                                        if overview-scroll.pair-champions : HorizontalLayout {
                                            spacing: 10px;
                                            VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                                Label { text: "ALLY CHAMPIONS"; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                                ChampionTable { rows: root.ally-champions; footer: root.ally-champ-footer; accent: Theme.ally; sort-column: root.overview-sort-col[2]; sort-descending: root.overview-sort-desc[2]; sort(c) => {root.sort-overview(2, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                            }
                                            VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                                Label { text: "OPPONENT CHAMPIONS"; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                                ChampionTable { rows: root.enemy-champions; footer: root.enemy-champ-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[3]; sort-descending: root.overview-sort-desc[3]; sort(c) => {root.sort-overview(3, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                            }
                                        }
                                        if !overview-scroll.pair-champions : VerticalLayout {
                                            spacing: 8px;
                                            Label { text: "ALLY CHAMPIONS"; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                            ChampionTable { rows: root.ally-champions; footer: root.ally-champ-footer; accent: Theme.ally; sort-column: root.overview-sort-col[2]; sort-descending: root.overview-sort-desc[2]; sort(c) => {root.sort-overview(2, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                            Label { text: "OPPONENT CHAMPIONS"; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                            ChampionTable { rows: root.enemy-champions; footer: root.enemy-champ-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[3]; sort-descending: root.overview-sort-desc[3]; sort(c) => {root.sort-overview(3, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                        }
                                    }
                                }
                                matchups-section := VerticalLayout {
                                    spacing: 4px;
                                    HorizontalLayout { height: 30px; spacing: 6px;
                                        Label { text: "MATCHUPS"; font-size: 20px; font-weight: 600; horizontal-stretch: 1; }
                                        for mode[i] in ["HEAD 2 HEAD", "ALL"] : AnalysisTab {
                                            width: i == 0 ? 100px : 54px; size: Theme.small; caption: mode;
                                            active: root.head-to-head == (i == 0); accent: Theme.ally;
                                            press => {root.head-to-head = i == 0; root.refresh();}
                                        }
                                    }
                                    Label {
                                        text: "Champion winrates normalized out (30-day data). Footer aggregates visible matchups in rating space; summary Matchups always uses all role pairs.";
                                        font-family: Theme.body; font-size: 11px; color: Theme.muted; wrap: word-wrap;
                                    }
                                    MatchupTable { rows: root.matchups; footer: root.matchup-footer; sort-column: root.overview-sort-col[4]; sort-descending: root.overview-sort-desc[4]; sort(c) => {root.sort-overview(4, c);} inspect(enemy,pick) => {root.inspect(enemy,pick,false);} decompose(r) => {root.decompose(r);} }
                                }
                                duos-section := VerticalLayout {
                                    spacing: 6px;
                                    Label {
                                        text: "Champion winrates normalized out (30-day data). Footer combines all team duos in rating space. Click either champion to inspect, or a winrate for the observed sample.";
                                        font-family: Theme.body; font-size: 11px; color: Theme.muted; wrap: word-wrap;
                                    }
                                    if overview-scroll.pair-duos : HorizontalLayout {
                                        spacing: 10px;
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "ALLY DUOS"; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                            DuoTable { rows: root.ally-duos; footer: root.ally-duo-footer; accent: Theme.ally; sort-column: root.overview-sort-col[5]; sort-descending: root.overview-sort-desc[5]; sort(c) => {root.sort-overview(5, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                        }
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "OPPONENT DUOS"; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                            DuoTable { rows: root.enemy-duos; footer: root.enemy-duo-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[6]; sort-descending: root.overview-sort-desc[6]; sort(c) => {root.sort-overview(6, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                        }
                                    }
                                    if !overview-scroll.pair-duos : VerticalLayout {
                                        spacing: 8px;
                                        Label { text: "ALLY DUOS"; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                        DuoTable { rows: root.ally-duos; footer: root.ally-duo-footer; accent: Theme.ally; sort-column: root.overview-sort-col[5]; sort-descending: root.overview-sort-desc[5]; sort(c) => {root.sort-overview(5, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                        Label { text: "OPPONENT DUOS"; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                        DuoTable { rows: root.enemy-duos; footer: root.enemy-duo-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[6]; sort-descending: root.overview-sort-desc[6]; sort(c) => {root.sort-overview(6, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                    }
                                }
                                ScalingChart { height: 440px; bucket <=> root.scale-bucket; ally-curve: root.ally-curve; enemy-curve: root.enemy-curve; scale-span: root.scale-span; }
                                Label { height: 32px; wrap: word-wrap; color: Theme.muted; font-size: 12px;
                                    text: "Impact is the adjusted winrate minus 50% in percentage points. Team winrate includes all pairs on both teams. Pair effects use 30-day data and aren’t additive."; }
                            }
                        }
                        if root.category == 0 : HorizontalLayout { height: 30px; spacing: 4px;
                            Label { text: root.head-to-head ? "SAME ROLE" : "ALL ROLE PAIRS"; font-size: Theme.heading; font-weight: 600; }
                            for mode[i] in ["HEAD 2 HEAD", "ALL"] : AnalysisTab {
                                width: i == 0 ? 100px : 54px; size: Theme.small; caption: mode;
                                active: root.head-to-head == (i == 0); accent: root.team-color;
                                press => {root.head-to-head = i == 0; root.refresh();}
                            }
                        }
                        if root.category == 4 : scale-scroll := ScrollView {
                            vertical-stretch: 1;
                            VerticalLayout {
                                ScalingChart { height: max(348px, scale-scroll.visible-height); bucket <=> root.scale-bucket;
                                    ally-curve: root.ally-curve; enemy-curve: root.enemy-curve; scale-span: root.scale-span; }
                            }
                        }
                        if root.category == 3 || root.category == 5 : Rectangle {
                            vertical-stretch: 1;
                            if root.insights.length == 0 : Label { horizontal-alignment: center; color: Theme.muted; text: "No notable trends yet. Add more picks to compare teams."; }
                            ListView {
                                visible: root.insights.length > 0;
                                for item in root.insights : InsightCard { item: item; }
                            }
                        }
                        if root.category >= 0 && root.category < 3 : Rectangle {
                            height: 24px;
                            AnalysisColumns { x: 0px; width: parent.width - 14px; header: true; category: root.category; opponent: root.opponent; }
                        }
                        if root.category >= 0 && root.category < 3 : table-body := Rectangle {
                            vertical-stretch: 1;
                            if root.details.length == 0 : Label { horizontal-alignment: center; color: Theme.muted; wrap: word-wrap;
                                text: root.category == 0 ? root.head-to-head ? "No same-role matchups yet. Choose All to compare across roles." : "Pick a champion on each side to compare matchups." : root.category == 1 ? "Pick two champions on this team to see synergy." : root.ignore-winrates ? "Base winrates are off. Turn them on in Settings for individual strength." : "Pick a champion to see individual strength.";
                            }
                            ListView {
                                visible: root.details.length > 0;
                                for line[i] in root.details : Rectangle {
                                    height: 48px; background: hover.has-hover ? Theme.surface : mod(i,2) == 0 ? Theme.primary : Theme.background;
                                    animate background { duration: Theme.feedback; easing: ease-out; }
                                    AnalysisColumns { x: 0px; width: table-body.width - 14px; category: root.category; opponent: root.opponent; detail: line; }
                                    hover := TouchArea { mouse-cursor: pointer;
                                        clicked => {
                                            if self.mouse-x > parent.width - 172px { root.decompose(line.reading); }
                                            else if root.category == 2 || self.mouse-x < (parent.width - 274px) / 2 { root.inspect(root.opponent,line.first,false); }
                                            else { root.inspect(root.category == 0 ? !root.opponent : root.opponent,line.second,false); }
                                        }
                                    }
                                }
                            }
                        }
                        if root.category >= 0 && root.category != 4 : Label { height: 42px; wrap: word-wrap; color: Theme.muted; font-size: 13px;
                            text: root.category == 5 ? "Pair effects use 30-day data and aren’t additive. Possible picks show pair fit, not full draft scores. pp = percentage points." : root.category == 3 ? "Green favors the selected team; red flags a risk. Estimates change as picks come in. pp = percentage points." : "Impact is the adjusted winrate minus 50% in percentage points. Team winrate includes all pairs on both teams.";
                        }
                    }
                    if !root.analysis : VerticalLayout {
                        spacing: 0px; vertical-stretch: 1; padding-top: 10px;
                    HorizontalLayout {
                        spacing: root.width < 1140px ? 8px : 16px; height: 38px;
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.surface; border-radius: 6px;
                            border-width: 1px; border-color: root.draft-search-focused ? Theme.ally : transparent;
                            Path { x: 12px; width: 18px; height: 18px; viewbox-width: 24; viewbox-height: 24;
                                stroke: Theme.muted; stroke-width: 1.8px;
                                commands: "M17 10 A7 7 0 1 1 3 10 A7 7 0 1 1 17 10 M15 15 L22 22";
                            }
                            if root.query == "" : Label { x: 40px; text: "SEARCH"; font-size: 18px; color: Theme.muted; }
                            search := TextInput {
                                x: 40px; width: parent.width - 72px; height: parent.height;
                                enabled: !root.settings-open && !root.filters-open;
                                color: Theme.text; font-size: 18px; vertical-alignment: center; single-line: true;
                                accessible-role: text-input; accessible-label: "Search champions";
                                property <int> request: root.search-request;
                                changed request => { self.focus(); self.select-all(); }
                                changed has-focus => { root.draft-search-focused = self.has-focus; }
                                text <=> root.query; edited => {root.refresh();}
                            }
                            TouchArea { x: 0px; width: 40px; mouse-cursor: text; clicked => {search.focus();} }
                            if root.query == "" : TouchArea { x: parent.width - 32px; width: 32px; mouse-cursor: text; clicked => {search.focus();} }
                            if root.query != "" : FlatAction { x: parent.width - 32px; width: 32px; caption: "×"; size: 22px; accessible-label: "Clear search";
                                press => { root.query = ""; root.refresh(); root.search-request += 1; }
                            }
                        }
                        Rectangle { width: 158px; background: Theme.border; border-radius: 6px; clip: true;
                            HorizontalLayout { padding: 1px; spacing: 1px;
                                Segment { width: 60px; caption: "ALLY"; active: !root.opponent; press => {root.select-side(false,-1);} }
                                Segment { caption: "OPPONENT"; active: root.opponent; press => {root.select-side(true,-1);} }
                            }
                        }
                        Rectangle { width: root.width < 1140px ? 196px : 266px; background: Theme.border; border-radius: 6px; clip: true;
                            HorizontalLayout { padding: 1px; spacing: 1px;
                                for title[i] in ["Top", "Jungle", "Mid", "Bottom", "Support"] : Segment {
                                    accessible-label: title; active: root.filter == i;
                                    property <Pick> pick: root.opponent ? root.enemies[i] : root.allies[i];
                                    available: self.pick.key == "" || (self.pick.hovering && !root.analyze-hovers);
                                    RoleIcon { slot: i; width: 28px; height: 28px; opacity: parent.active || parent.hovered ? 1 : 0.75; }
                                    press => { if self.available || self.active {root.filter = self.active ? -1 : i; root.refresh();} }
                                }
                            }
                        }
                        FlatAction { width: 32px; accessible-label: "Minimum game count (7d)"; active: root.filters-open;
                            Path { width: 24px; height: 24px; viewbox-width: 24; viewbox-height: 24;
                                fill: parent.ink; commands: "M2 4 Q12 2 22 4 V7 L14 15 V20 L10 22 V15 L2 7 Z";
                            }
                            press => { root.filter-index = root.min-games == 1000 ? 0 : root.min-games == 2500 ? 1 : root.min-games == 5000 ? 2 : 3; root.filters-open = true; keys.focus(); }
                            if self.hovered && !root.filters-open : HoverTip { y: -30px; x: parent.width - self.width; caption: "Minimum games (7d): " + root.min-games; }
                        }
                        FlatAction { width: 32px; accessible-label: "Analyze hovered champions"; active: root.analyze-hovers;
                            Path { width: 24px; height: 24px; viewbox-width: 24; viewbox-height: 24;
                                stroke: parent.ink; stroke-width: 2px; opacity: parent.hovered || parent.active ? 1 : 0.5;
                                commands: "M2 12 Q12 -4 22 12 Q12 28 2 12 Z M15 12 A3 3 0 1 1 9 12 A3 3 0 1 1 15 12";
                            }
                            if !root.analyze-hovers : Path { width: 24px; height: 24px; viewbox-width: 24; viewbox-height: 24;
                                stroke: parent.ink; stroke-width: 2px; commands: "M2 2 L22 22";
                            }
                            press => {root.analyze-hovers = !root.analyze-hovers; root.preview-key = ""; root.save-settings();}
                            if self.hovered : HoverTip { y: -30px; x: parent.width - self.width; caption: "Analyze hovered champions: " + (root.analyze-hovers ? "On" : "Off"); }
                        }
                    }
                    Rectangle { height: 16px; }
                    Rectangle {
                        height: 48px; background: Theme.primary;
                        headings := DraftColumns { x: 0px; width: parent.width - 14px; header: true;
                            show-advanced: root.show-advanced-winrates;
                            sort-column: root.sort-column; sort-descending: root.sort-descending;
                            sort(column) => { root.sort-by(column); }
                            show-games: root.width >= 1400px;
                        }
                        if !root.opponent : FlatAction {
                            x: 0px; width: 34px; accessible-label: "Favorites only";
                            Label { text: "★"; color: root.pool-only ? Theme.gold : parent.ink; font-size: 23px; horizontal-alignment: center; }
                            press => { root.pool-only = !root.pool-only; root.refresh(); }
                            if self.hovered : HoverTip { x: 0px; y: -24px; caption: root.pool-only ? "Show all suggestions" : "Favorites only"; }
                        }
                        Rectangle { height: 1px; y: parent.height - 1px; background: Theme.border; }
                    }
                    Rectangle {
                        vertical-stretch: 1;
                        if root.rows.length == 0 : VerticalLayout {
                            alignment: center; spacing: 12px;
                            Label {
                                                            text: !root.ready ? root.notice
                                                                : root.draft-full ? "Draft complete. Open Draft Analysis to review both teams."
                                                                : root.team-full ? "This team is full. Switch teams to see available picks."
                                                                : root.pool-only && !root.opponent ? "No eligible favorites. Turn off Favorites only or edit your favorites in Settings."
                                                                : "No eligible picks. Try another role or team.";
                                                            wrap: word-wrap; horizontal-alignment: center;
                                                        }
                            if root.failed : Chip { caption: "Retry download"; press => {root.retry();} }
                        }
                        ListView {
                            property <int> selection: root.selected-row;
                            changed selection => { if self.selection >= 0 && self.selection < root.rows.length { self.ensure-row-visible(self.selection, ScrollBehavior.instant); } }
                            visible: root.rows.length > 0;
                            for row[i] in root.rows : Rectangle {
                                property <bool> selected: root.selected-row == i;
                                property <bool> hovered: hit.has-hover || star.has-hover || preview.hovered;
                                property <color> accent: root.opponent ? Theme.opponent : Theme.ally;
                                opacity: row.unavailable || row.banned ? 0.55 : 1;
                                height: 61px; background: selected ? accent.with-alpha(0.2) : hovered ? Theme.surface : Theme.primary;
                                Rectangle { height: 1px; y: parent.height - 1px; background: Theme.surface; }
                                animate background { duration: Theme.feedback; easing: ease-out; }
                                if selected : Rectangle { x: 0px; width: 3px; background: parent.accent; }
                                DraftColumns { x: 0px; width: headings.width; entry: row;
                                    reveal: parent.selected || parent.hovered; star-hover: star.has-hover;
                                    show-advanced: root.show-advanced-winrates;
                                    sort-column: root.sort-column; sort-descending: root.sort-descending;
                                    show-games: headings.show-games;
                                }
                                star := TouchArea { x: 0px; width: 37px; mouse-cursor: pointer; clicked => {root.favorite(row.key,row.slot);} }
                                hit := TouchArea { x: star.width; width: preview.x - self.x; mouse-cursor: pointer;
                                    function update-pointer() {
                                        if self.has-hover {
                                            root.point-at(i, self.absolute-position.x + self.mouse-x, self.absolute-position.y + self.mouse-y,
                                                root.show-advanced-winrates && !headings.show-base);
                                        }
                                    }
                                    changed mouse-x => { self.update-pointer(); }
                                    changed mouse-y => { self.update-pointer(); }
                                    changed has-hover => {
                                        self.update-pointer();
                                        if !self.has-hover && root.hint-index == i {
                                            root.hint-index = -1; root.hover-note = "";
                                        }
                                    }
                                    clicked => {
                                        if root.live {root.show-preview(row);} else {root.assign(row.key,row.slot);}
                                    }
                                }
                                preview := FlatAction { width: 34px; x: headings.width - self.width; accessible-label: "Analyze " + row.pick.name;
                                    active: parent.selected || parent.hovered; background: self.hovered ? Theme.border : transparent;
                                    Path { width: 21px; height: 21px; viewbox-width: 24; viewbox-height: 24;
                                        stroke: preview.ink; stroke-width: 1.8px;
                                        commands: "M2 3 H22 M4 3 V17 H20 V3 M8 13 V10 M12 13 V6 M16 13 V8 M12 17 V20 M8 22 L12 20 L16 22";
                                    }
                                    press => {root.inspect(root.opponent, row.pick, true);}
                                    changed hovered => {
                                        if self.hovered { root.hint-index = -1; root.hover-note = "Analysis · Ctrl+Enter for pick guide"; }
                                        else if root.hint-index < 0 { root.hover-note = ""; }
                                    }
                                }
                            }
                        }
                    }
                    if root.ready && root.notice != "" : Label { height: 26px; color: Theme.muted; font-size: 13px; text: root.notice; }
                    }
                    if root.live && (root.offer-import || root.imported-count > 0) : Rectangle {
                        height: 40px; background: Theme.surface; border-radius: 6px;
                        HorizontalLayout { padding: 4px; padding-left: 12px; spacing: 8px;
                            Label { text: "★"; color: Theme.gold; width: 22px; }
                            Label { horizontal-stretch: 1;
                                text: root.offer-import ? "Import " + root.import-count + (root.import-count == 1 ? " new League favorite?" : " new League favorites?")
                                    : "Imported " + root.imported-count + (root.imported-count == 1 ? " League favorite" : " League favorites"); }
                            if root.offer-import : SettingButton { width: 90px; active: true; caption: "Import"; press => {root.import-favorites();} }
                            SettingButton { width: 90px; caption: root.offer-import ? "Not now" : "Dismiss"; press => {root.dismiss-import();} }
                        }
                    }
                }
                Sidebar {
                    width: root.width / 6; heading: "OPPONENT"; rate: root.enemy-rate; winrate: root.enemy-winrate; accent: Theme.opponent;
                    picks: root.enemies; order: root.enemy-order; mix: root.enemy-mix; live: root.live;
                                        selected: root.selected-enemy ? root.selected-position : -1;
                    inspect(pick) => {root.inspect(true,pick,false);}
                    choose(i) => { root.select-side(true,i); } remove(i) => { root.remove(true,i); } stats(i) => {root.stats(true,i);}
                    lock_role(slot, target) => { root.lock_role(true, slot, target); }
                    options(role, position) => { root.open-card-menu(true, role, position); }
                    hover(role, entered) => { root.hover-card(true, role, entered); }
                }
            }
        }
        if root.hint-index >= 0 && root.hint-index < root.rows.length && root.hints.length > 0 && !root.analysis && !root.settings-open && !root.card-menu && !root.filters-open && !root.report-open && !root.reading-open && !root.options-open && !root.shortcuts-open && !root.faq-open : Rectangle {
            width: 394px; height: 50px + root.hints.length * 56px;
            x: root.hint-x + self.width + 22px < root.width ? root.hint-x + 14px : root.hint-x - self.width - 14px;
            y: clamp(root.hint-y - 20px, 6px, root.height - self.height - 6px);
            background: #141414fa; border-radius: 8px; border-width: 1px; border-color: Theme.border;
            VerticalLayout { padding: 12px;
                Label { height: 26px; text: root.rows[root.hint-index].pick.name.to-uppercase() + " · " + root.rows[root.hint-index].pick.role; font-weight: 700; }
                for hint in root.hints : VerticalLayout {
                    height: 56px;
                    Label { height: 22px; text: hint.title; color: hint.direction > 0 ? Theme.gain : Theme.loss; }
                    if hint.pairs.length == 0 : Label { text: hint.message; font-family: Theme.body; font-size: 13px; }
                    if hint.pairs.length > 0 : Rectangle {
                        for pair[index] in hint.pairs : HorizontalLayout {
                            x: index * 124px; width: 120px; height: 30px; spacing: 5px;
                            if pair.icon.w > 0 : Avatar { width: 28px; height: 28px; icon: pair.icon; }
                            VerticalLayout {
                                Label { text: pair.name; font-family: Theme.body; font-size: 12px; }
                                Label { text: pair.effect; font-size: 13px; color: hint.direction > 0 ? Theme.gain : Theme.loss; }
                            }
                        }
                    }
                }
            }
        }
        if root.report-open : Rectangle {
            background: #000000aa;
            TouchArea { clicked => { root.close-reports(); } }
            Rectangle {
                width: min(780px, root.width - 48px); height: min(root.height - 40px, 690px);
                background: Theme.panel; border-color: Theme.border; border-width: 1px; border-radius: 10px;
                TouchArea {}
                VerticalLayout { padding: 18px; spacing: 10px;
                    HorizontalLayout { height: 44px; spacing: 10px;
                        Identity { horizontal-stretch: 1; pick: root.report-pick; }
                        Label { text: root.report-enemy ? "OPPONENT" : "ALLY"; font-weight: 700; color: root.report-enemy ? Theme.opponent : Theme.ally; }
                        if root.report.build != "" : Chip { width: 110px; caption: root.provider; press => {root.open-link(root.report.build);} }
                        Chip { width: 100px; caption: "Pick guide"; press => {
                            root.close-reports();
                            if root.report-pick.key == root.trial-pick.key {
                                root.preview-key = root.report-pick.key; root.preview-slot = root.report-pick.slot;
                                root.focus-key = ""; root.opponent = root.report-enemy; root.category = 5; root.analysis = true; root.refresh();
                            } else { root.inspect-pick(root.report-enemy, root.report-pick.key); }
                        } }
                        Chip { width: 90px; caption: "Close · Esc"; press => { root.close-reports(); } }
                    }
                    if root.trial-pick.key != "" : Label { height: 18px; text: "PREVIEW  ·  " + root.trial-pick.name + " · " + root.trial-pick.role; font-size: 13px; color: Theme.secondary; }
                    HorizontalLayout { height: 64px; spacing: 8px;
                        for m[i] in root.report.metrics : SummaryCard {
                            metric: m; accent: root.report-enemy ? Theme.opponent : Theme.ally;
                            if i == 0 && root.report.base.title != "" : TouchArea { mouse-cursor: pointer; clicked => { root.decompose(root.report.base); } }
                        }
                    }
                    if root.report.summary_note != "" : Label {
                        text: root.report.summary_note;
                        font-family: Theme.body; font-size: 11px; color: Theme.muted; wrap: word-wrap;
                    }
                    ScrollView { vertical-stretch: 1;
                        VerticalLayout { spacing: 8px; padding-right: 4px;
                            if root.report.insights.length > 0 : VerticalLayout {
                                spacing: 5px;
                                HorizontalLayout { height: 22px; spacing: 8px;
                                    Label { text: "CHAMPION INSIGHTS"; font-size: 16px; font-weight: 700; color: Theme.secondary; }
                                    if root.report.risk_label != "" : Label { horizontal-stretch: 1; text: root.report.risk_label; font-family: Theme.body; font-size: 11px; color: Theme.muted; horizontal-alignment: right; }
                                }
                                for hint in root.report.insights : hint-card := Rectangle {
                                    property <color> tint: hint.direction > 0 ? Theme.gain : Theme.loss;
                                    height: 36px; background: Theme.primary; border-radius: 5px;
                                    Rectangle { x: 0px; width: 3px; background: hint-card.tint; }
                                    HorizontalLayout { padding-left: 10px; padding-right: 8px; padding-top: 3px; padding-bottom: 3px; spacing: 6px;
                                        Label { width: 112px; text: hint.title.to-uppercase(); font-size: 13px; font-weight: 700; font-italic: true; color: hint-card.tint; }
                                        if hint.pairs.length == 0 : Label { horizontal-stretch: 1; text: hint.message; font-family: Theme.body; font-size: 12px; color: Theme.text; }
                                        for pair in hint.pairs : Rectangle {
                                            horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                                            background: pair-hit.has-hover ? Theme.surface : #101010; border-radius: 4px;
                                            HorizontalLayout { padding-left: 4px; padding-right: 4px; spacing: 4px;
                                                if pair.icon.w > 0 : VerticalLayout { alignment: center; Avatar { width: 20px; height: 20px; icon: pair.icon; } }
                                                Label { horizontal-stretch: 1; text: pair.name; font-family: Theme.body; font-size: 12px; color: Theme.text; }
                                                Label { text: pair.effect; font-size: 12px; font-weight: 700; color: hint.direction > 0 ? Theme.gain : Theme.loss; }
                                            }
                                            pair-hit := TouchArea {
                                                mouse-cursor: pointer;
                                                clicked => { root.follow(hint.relation == "vs" ? !root.report-enemy : root.report-enemy, pair.pick); }
                                            }
                                        }
                                    }
                                }
                            }
                            Label { height: 18px; text: "Select a champion to follow its report, or a games/winrate cell for the observed sample. Pair rates remove individual champion strength."; font-family: Theme.body; font-size: 11px; color: Theme.muted; }
                            for group[g] in ["MATCHUPS", "DUOS"] : VerticalLayout {
                                height: self.preferred-height; spacing: 3px;
                                Label { height: 28px; text: group; font-weight: 700; color: Theme.secondary; }
                                for line in root.report.lines : Rectangle {
                                    property <bool> matches: (line.relation == "vs") == (g == 0);
                                    height: matches ? 42px : 0px; visible: matches;
                                    background: link.has-hover || rate.has-hover ? Theme.surface : Theme.primary; border-radius: 4px;
                                    HorizontalLayout { padding-left: 10px; padding-right: 10px; spacing: 8px;
                                        Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                                            Identity { pick: line.second; }
                                            link := TouchArea { mouse-cursor: pointer; clicked => { root.follow(g == 0 ? !root.report-enemy : root.report-enemy, line.second); } }
                                        }
                                        Rectangle { width: 290px;
                                            HorizontalLayout { spacing: 8px;
                                                Label { width: 104px; text: line.games + " games"; color: Theme.muted; horizontal-alignment: right; font-size: 14px; }
                                                Label { width: 88px; text: line.games == "0" ? "—" : line.impact.rate; color: line.games == "0" ? Theme.muted : Theme.rating(line.impact.winrate); horizontal-alignment: right; }
                                                Label { width: 82px; text: line.games == "0" ? "—" : line.impact.value; color: line.games == "0" ? Theme.muted : line.impact.direction > 0 ? Theme.gain : line.impact.direction < 0 ? Theme.loss : Theme.text; horizontal-alignment: right; }
                                            }
                                            rate := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(line.reading); } }
                                        }
                                    }
                                }
                            }
                            if root.report.lines.length == 0 : Label { height: 28px; text: "Add more picks to see pair effects."; font-family: Theme.body; font-size: 13px; color: Theme.muted; }
                        }
                    }
                }
            }
        }
        if root.reading-open : Rectangle {
            background: #000000bb;
            TouchArea { clicked => { root.dismiss(); } }
            Rectangle {
                width: min(640px, root.width - 48px); height: 266px; background: Theme.panel; border-radius: 10px; border-color: Theme.border; border-width: 1px;
                TouchArea {}
                VerticalLayout { padding: 20px; spacing: 10px;
                    HorizontalLayout { height: 32px; spacing: 8px;
                        Label { horizontal-stretch: 1; text: "WINRATE DECOMPOSITION"; font-size: 22px; font-weight: 700; }
                        Chip { width: 98px; caption: "Close · Esc"; press => {root.dismiss();} }
                    }
                    HorizontalLayout { height: 20px; spacing: 8px;
                        Label { text: root.reading.title; color: Theme.secondary; font-weight: 600; }
                        if root.reading.kind != "" : Label { text: "·  " + root.reading.kind; font-family: Theme.body; font-size: 12px; color: Theme.muted; }
                        if root.reading.risk_label != "" : Label { horizontal-stretch: 1; text: root.reading.risk_label; font-family: Theme.body; font-size: 12px; color: Theme.muted; horizontal-alignment: right; }
                    }
                    HorizontalLayout { height: 82px; spacing: 8px;
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.primary; border-radius: 5px;
                            VerticalLayout { alignment: center; spacing: 2px; padding: 6px;
                                Label { text: "ADJUSTED (MODEL)"; horizontal-alignment: center; font-size: 12px; color: Theme.muted; }
                                Label { text: root.reading.has_observed ? root.reading.adjusted : "—"; font-size: 24px; font-weight: 700; horizontal-alignment: center; color: root.reading.has_observed ? Theme.rating(root.reading.adjusted_wr) : Theme.muted; }
                                Label { text: "Risk-weighted"; horizontal-alignment: center; font-family: Theme.body; font-size: 10px; color: Theme.muted; }
                            }
                        }
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.primary; border-radius: 5px;
                            VerticalLayout { alignment: center; spacing: 2px; padding: 6px;
                                Label { text: "OBSERVED SAMPLE"; horizontal-alignment: center; font-size: 12px; color: Theme.muted; }
                                Label { text: root.reading.observed; font-size: 24px; font-weight: 700; horizontal-alignment: center; color: root.reading.has_observed ? Theme.rating(root.reading.observed_wr) : Theme.muted; }
                                Label { text: "Without risk prior"; horizontal-alignment: center; font-family: Theme.body; font-size: 10px; color: Theme.muted; }
                            }
                        }
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.primary; border-radius: 5px;
                            VerticalLayout { alignment: center; spacing: 2px; padding: 6px;
                                Label { text: "OBSERVED GAMES"; horizontal-alignment: center; font-size: 12px; color: Theme.muted; }
                                Label { text: root.reading.games; font-size: 24px; font-weight: 700; horizontal-alignment: center; color: Theme.text; }
                                Label { text: "Dataset sample size"; horizontal-alignment: center; font-family: Theme.body; font-size: 10px; color: Theme.muted; }
                            }
                        }
                    }
                    Label {
                        text: root.reading.explanation != "" ? root.reading.explanation : "The model shrinks small samples toward the baseline according to your risk setting. Observed pair rates normalize out individual champion winrates.";
                        font-family: Theme.body; color: Theme.muted; font-size: 12px; wrap: word-wrap;
                    }
                }
            }
        }
        if root.card-menu : Rectangle {
            TouchArea { clicked => { root.card-menu = false; } }
            Rectangle {
                width: 232px; height: root.menu-role < 0 ? 92px : root.live ? 180px : 218px;
                x: root.menu-enemy ? root.width * 5 / 6 - self.width : root.width / 6;
                y: root.menu-role < 0 ? 64px : min(root.height - self.height - 8px, 180px + root.menu-position * (root.height - 180px) / 5);
                background: Theme.surface; border-color: Theme.border; border-width: 1px; border-radius: 7px;
                TouchArea {}
                VerticalLayout { padding: 10px; spacing: 6px;
                    Label { height: 26px; font-size: 19px; font-weight: 600;
                        text: root.menu-role < 0 ? (root.menu-enemy ? "Opponent team" : "Ally team") : root.menu-filled ? root.menu-pick.name : "Pick " + (root.menu-position + 1); }
                    if root.menu-role < 0 : Chip { caption: "Reset team"; press => { root.card-menu = false; root.reset-team(root.menu-enemy); } }
                    if root.menu-role >= 0 && !root.live : Chip { enabled: root.menu-filled; caption: "Reset pick    R"; press => { root.card-menu = false; root.remove(root.menu-enemy, root.menu-role); } }
                    if root.menu-role >= 0 : Chip { enabled: root.menu-filled; caption: root.provider + "    B"; press => { root.card-menu = false; root.stats(root.menu-enemy, root.menu-role); } }
                    if root.menu-role >= 0 : Chip { enabled: root.menu-filled; caption: "Analysis    F"; press => { root.inspect(root.menu-enemy, root.menu-pick, false); root.card-menu = false; } }
                    if root.menu-role >= 0 : Label { height: 18px; color: Theme.muted; text: !root.menu-filled ? "Role hint" : !root.live && root.menu-pick.pinned ? "Click locked role to unlock" : "Lock role"; }
                    if root.menu-role >= 0 : HorizontalLayout { height: 32px;
                        for title[i] in ["Top", "Jungle", "Mid", "Bottom", "Support"] : FlatAction {
                            accessible-label: title; active: root.menu-filled ? root.menu-pick.pinned && root.menu-role == i : root.menu-pick.hint-role == i;
                            background: self.active ? Theme.ally.with-alpha(0.25) : self.hovered ? Theme.border : transparent;
                            RoleIcon { slot: i; width: 24px; height: 24px; opacity: parent.active || parent.hovered ? 1 : 0.65; }
                            press => {
                                root.card-menu = false;
                                if root.menu-filled { root.lock_role(root.menu-enemy, root.menu-role, i); }
                                else if !root.live { root.hint-role(root.menu-enemy, root.menu-position, i); }
                            }
                        }
                    }
                }
            }
        }
        if root.filters-open : Rectangle {
            TouchArea { clicked => { root.filters-open = false; } }
            Rectangle {
                x: root.width * 5 / 6 - self.width - 50px; y: 176px + (root.save-error == "" ? 0px : 34px);
                width: 296px; height: 126px; background: Theme.surface;
                border-color: Theme.border; border-width: 1px; border-radius: 7px;
                TouchArea {}
                VerticalLayout { padding: 14px; spacing: 6px;
                    Label { text: "FILTERS"; font-size: 22px; font-weight: 600; }
                    Label { text: "MINIMUM GAME COUNT (7D)"; }
                    HorizontalLayout { spacing: 5px; height: 32px;
                        for count[i] in root.game-counts : Chip {
                            caption: count; active: root.min-games == count;
                            border-color: root.filter-index == i ? Theme.text : Theme.border;
                            press => { root.choose-games(count); }
                        }
                    }
                }
            }
        }
        if status-help.has-hover && !root.filters-open : HoverTip {
            x: root.width - self.width - 88px; y: 52px; caption: "Open League of Legends and sign in to sync champion select.";
        }
        if !root.settings-open && !root.options-open && !root.shortcuts-open && !root.faq-open && (gear.hovered || more.hovered) : HoverTip {
            x: root.width - self.width - 10px; y: 54px; caption: gear.hovered ? "Settings · Ctrl+," : "Build site, links and shortcuts · F10";
        }
        if root.settings-open : Rectangle {
            background: #000000aa;
            TouchArea { clicked => { root.close-settings(); } }
            Rectangle {
                width: 680px; height: min(root.height - 16px, 760px);
                background: Theme.primary; border-width: 1px; border-color: Theme.border; border-radius: 8px;
                accessible-role: groupbox; accessible-label: "Draft settings";
                TouchArea {}
                VerticalLayout {
                    padding: 18px; spacing: 8px;
                    HorizontalLayout { height: 34px;
                        Label { text: "SETTINGS"; font-size: 28px; font-weight: 600; }
                        SettingButton { caption: "Close · Esc"; width: 94px; press => {root.close-settings();} }
                    }
                    if root.save-error != "" : Label { text: root.save-error; color: #ff907d; height: 20px; }
                    ScrollView {
                        vertical-stretch: 1;
                        VerticalLayout {
                            spacing: 8px;
                            Label { text: "DRAFT"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 32px;
                                Label { text: "Ignore individual champion winrates"; horizontal-stretch: 1; }
                                Switch { checked <=> root.ignore-winrates; toggled => { root.save-settings(); } }
                            }
                            HorizontalLayout { height: 32px; spacing: 6px;
                                Label { text: "Risk level"; width: 180px; }
                                for level[i] in ["Very low", "Low", "Medium", "High", "Very high"] : SettingButton {
                                    caption: level; active: root.risk == i; press => {root.risk = i; root.save-settings();}
                                }
                            }
                            Label { height: 18px; font-size: 12px; color: Theme.muted; text: "Lower risk gives less weight to results from small samples."; }
                            Label { text: "UI"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 32px;
                                Label { text: "Place favorites at top of suggestions"; horizontal-stretch: 1; }
                                Switch { checked <=> root.favorites-first; toggled => { root.save-settings(); } }
                            }
                            HorizontalLayout { height: 32px; spacing: 6px;
                                Label { text: "Place banned champion suggestions at"; width: 260px; }
                                for mode[i] in ["Bottom", "In place", "Hidden"] : SettingButton {
                                    caption: mode; active: root.ban-placement == i; press => {root.ban-placement = i; root.save-settings();}
                                }
                            }
                            HorizontalLayout { height: 32px; spacing: 6px;
                                Label { text: "Place unowned champion suggestions at"; width: 260px; }
                                for mode[i] in ["Bottom", "In place", "Hidden"] : SettingButton {
                                    caption: mode; active: root.unavailable-mode == i; press => {root.unavailable-mode = i; root.save-settings();}
                                }
                            }
                            HorizontalLayout { height: 32px;
                                Label { text: "Show advanced winrates"; horizontal-stretch: 1; }
                                Switch { checked <=> root.show-advanced-winrates; toggled => { root.save-settings(); } }
                            }
                            Label { text: "LEAGUE CLIENT"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 32px;
                                Label { text: "Disable League client integration"; horizontal-stretch: 1; }
                                Switch { checked <=> root.disable-lcu; toggled => { root.save-settings(); } }
                            }
                            HorizontalLayout { height: 32px; spacing: 6px;
                                Label { text: "Import favorites from League client"; horizontal-stretch: 1; }
                                if root.import-count > 0 : SettingButton { caption: "Import " + root.import-count; press => {root.import-favorites();} }
                                if root.import-count == 0 : Label {
                                    text: root.disable-lcu ? "Integration disabled" : !root.live ? "Available in champ select" : root.imported-count > 0 ? "Imported " + root.imported-count : "No new favorites";
                                    color: Theme.muted; font-size: Theme.small;
                                }
                            }
                            Label { text: "MISC"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 32px; spacing: 6px;
                                Label { text: "Favorite builds site"; width: 180px; }
                                for site[i] in root.sites : SettingButton {
                                    caption: site; active: root.site-index == i; press => {root.site-index = i; root.save-settings();}
                                }
                            }
                            HorizontalLayout { height: 32px; spacing: 6px;
                                Label { text: "Minimum games per week"; width: 180px; }
                                for count in root.game-counts : SettingButton {
                                    caption: count; active: root.min-games == count; press => {root.choose-games(count);}
                                }
                            }
                            HorizontalLayout { height: 32px;
                                Label { text: "Analyze hovers"; horizontal-stretch: 1; }
                                Switch { checked <=> root.analyze-hovers; toggled => { root.preview-key = ""; root.save-settings(); } }
                            }
                            if root.windows-desktop : VerticalLayout {
                                spacing: 8px;
                                Label { text: "WINDOWS"; font-size: 22px; font-weight: 600; }
                                HorizontalLayout { height: 32px;
                                    Label { text: "Minimize in game"; horizontal-stretch: 1; }
                                    Switch { checked <=> root.auto-minimize; toggled => { root.save-settings(); } }
                                }
                                HorizontalLayout { height: 32px;
                                    Label { text: "Start with Windows"; horizontal-stretch: 1; }
                                    Switch { checked <=> root.startup-enabled; enabled: !root.startup-busy; toggled => { if !root.startup-busy { root.set-startup(self.checked); } } }
                                }
                                if root.startup-error != "" : Label { text: root.startup-error; color: #ff907d; height: 20px; }
                            }
                            Label { text: "FAVORITE CHAMPIONS"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 32px;
                                Label { text: root.pool-count + " saved for this role"; color: Theme.gold; horizontal-stretch: 1; }
                                Label { text: "Favorites only (temporary)"; }
                                Switch { checked <=> root.pool-only; toggled => { root.refresh(); } }
                            }
                            HorizontalLayout { height: 32px; spacing: 5px;
                                for role[i] in ["Top", "Jungle", "Mid", "ADC", "Support"] : SettingButton {
                                    caption: role; active: root.pool-role == i; press => {root.pool-role = i; root.refresh();}
                                }
                            }
                            pool-input := ChampionSearch {
                                focus-request: root.pool-search-request; height: 32px;
                                placeholder-text: "Search all champions…  Ctrl+F"; text <=> root.pool-search;
                                changed text => { pool-list.selection = 0; }
                                edited => { root.refresh(); }
                                key-pressed(event) => {
                                    if event.modifiers.control || event.modifiers.alt || event.modifiers.meta || root.roster.length == 0 { return reject; }
                                    if event.text == Key.UpArrow || event.text == Key.DownArrow {
                                        pool-list.selection = clamp(pool-list.selection + (event.text == Key.UpArrow ? -1 : 1), 0, root.roster.length - 1);
                                        pool-list.ensure-row-visible(pool-list.selection, ScrollBehavior.instant);
                                        return accept;
                                    }
                                    if event.text == Key.Return {
                                        if !event.repeat && pool-list.selection < root.roster.length { root.favorite(root.roster[pool-list.selection].key, root.pool-role); }
                                        return accept;
                                    }
                                    return reject;
                                }
                            }
                            Rectangle { height: 200px;
                                if root.roster.length == 0 : Label { text: root.ready ? "No champions match your search." : "Favorites need draft data."; horizontal-alignment: center; color: Theme.muted; }
                                pool-list := ListView {
                                    property <int> selection;
                                    for entry[i] in root.roster : Rectangle {
                                        height: 42px; background: pool-input.has-focus && pool-list.selection == i ? Theme.ally.with-alpha(0.2) : toggle.has-hover ? Theme.surface : mod(i,2) == 0 ? Theme.primary : Theme.background;
                                        animate background { duration: Theme.feedback; easing: ease-out; }
                                        HorizontalLayout { padding-left: 12px; padding-right: 15px; spacing: 10px;
                                            VerticalLayout { alignment: center; Avatar { width: 30px; height: 30px; icon: entry.icon; } }
                                            Label { text: entry.name.to-uppercase(); }
                                            Label { text: entry.favorite ? "★  Favorite" : "+  Add"; horizontal-alignment: right; color: entry.favorite ? Theme.gold : Theme.muted; }
                                        }
                                        accessible-role: button; accessible-label: entry.name + (entry.favorite ? " · Remove from favorites" : " · Add to favorites");
                                        accessible-action-default => {root.favorite(entry.key,root.pool-role);}
                                        toggle := TouchArea { mouse-cursor: pointer; clicked => {root.favorite(entry.key,root.pool-role);} }
                                    }
                                }
                            }
                            Label { height: 20px; text: pool-input.has-focus ? "↑ ↓  Select champion    ·    Enter  Add or remove from favorites" : "Favorite filters apply to ally suggestions only. Bans, filled roles and minimum games still apply."; font-size: 12px; color: Theme.muted; wrap: word-wrap; }
                        }
                    }
                }
            }
        }
        }
        if root.options-open : Rectangle {
            TouchArea { clicked => { root.options-open = false; } }
            Rectangle {
                x: parent.width - self.width - 8px; y: 56px; width: 214px; height: 420px;
                background: Theme.primary; border-width: 1px; border-color: Theme.border; border-radius: 5px;
                TouchArea {}
                VerticalLayout {
                    padding: 10px;
                    Label { height: 27px; text: "BUILD SITE"; color: Theme.muted; font-size: Theme.small; }
                    for site[i] in root.sites : FlatAction {
                        caption: site; active: root.site-index == i;
                        background: self.hovered || root.menu-index == i ? Theme.surface : transparent;
                        press => { root.choose-option(i); }
                    }
                    Rectangle { height: 1px; background: Theme.border; }
                    FlatAction { caption: "FAQ";
                        background: self.hovered || root.menu-index == root.sites.length ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length); } }
                    FlatAction { caption: "Contact";
                        background: self.hovered || root.menu-index == root.sites.length + 1 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 1); } }
                    FlatAction { caption: "LeagueOfItems";
                        background: self.hovered || root.menu-index == root.sites.length + 2 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 2); } }
                    FlatAction { caption: "Donate";
                        background: self.hovered || root.menu-index == root.sites.length + 3 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 3); } }
                    FlatAction { caption: "Keyboard shortcuts · F1";
                        background: self.hovered || root.menu-index == root.sites.length + 4 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 4); } }
                }
            }
        }
        if root.shortcuts-open : Rectangle {
            background: #00000099;
            TouchArea { clicked => { root.shortcuts-open = false; } }
            Rectangle {
                width: 480px; height: 380px; background: Theme.primary; border-radius: 10px;
                border-width: 1px; border-color: Theme.border;
                TouchArea {}
                VerticalLayout {
                    padding: 22px; spacing: 8px;
                    HorizontalLayout {
                        Label { text: "KEYBOARD SHORTCUTS"; font-size: Theme.heading; font-weight: 700; }
                        Chip { caption: "Close · Esc"; width: 94px; press => {root.shortcuts-open = false;} }
                    }
                    for item in [
                        {key: "Ctrl+, / F10", action: "Settings / Options menu"},
                        {key: "Ctrl+F / Ctrl+K", action: "Search champions or pool"},
                        {key: "Ctrl+1–5 / Ctrl+0", action: "Top through Support / All roles"},
                        {key: "← →  /  H L", action: "Ally / Opponent outside search"},
                        {key: "↑ ↓  /  K J", action: "Highlight a recommendation"},
                        {key: "Enter", action: "Highlight first, then pick or preview live"},
                        {key: "Ctrl+Enter", action: "Preview highlighted or first result"},
                        {key: "Ctrl+D", action: "Toggle highlighted favorite"},
                        {key: "Ctrl+Shift+R", action: "Reset manual draft"},
                        {key: "Esc", action: "Clear search or go back"}
                    ] : HorizontalLayout {
                        Label { width: 148px; color: Theme.ally; font-weight: 600; text: item.key; }
                        Label { text: item.action; }
                    }
                }
            }
        }
        if root.faq-open : Rectangle {
            background: #00000099;
            TouchArea { clicked => { root.faq-open = false; } }
            Rectangle {
                width: 640px; height: min(root.height - 40px, 620px);
                background: Theme.primary; border-radius: 10px; border-width: 1px; border-color: Theme.border;
                TouchArea {}
                VerticalLayout {
                    padding: 22px; spacing: 8px;
                    HorizontalLayout {
                        Label { text: "FAQ"; font-size: Theme.heading; font-weight: 700; }
                        Chip { caption: "Close · Esc"; width: 94px; press => {root.faq-open = false;} }
                    }
                    ScrollView {
                        vertical-stretch: 1;
                        VerticalLayout {
                            spacing: 8px;
                            Label { text: "WHAT IS DRAFTGAP?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "DraftGap is a tool to help you pick the best champion for each situation. In the table, you can see all possible champions to pick, and their winrates when picked in this teamcomp."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "HOW DOES THIS WORK?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "DraftGap analyzes base champion winrates, duos within each team, and every matchup between the two teams. It calculates the winrate of each team comp after picking a possible champion and shows this in the table."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "DOES DRAFTGAP HAVE ANY SHORTCOMINGS?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "DraftGap is not perfect. Team comp identity (engage, poke) and damage composition are not used in the calculation, though damage shares are shown above each team winrate. The tool relies on data rather than opinions."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "WHERE IS THE DATA FROM?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "The data are current Plat+ Lolalytics solo/duo winrates from all regions of the last 30 days. The data is updated every 24 hours."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "HOW DOES THE RISK LEVEL WORK?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "The risk level controls how much to trust small sample sizes. Higher risk recommends duos and matchups with small samples, which can be inaccurate but may reveal strong niche options."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "Questions, feedback, bug reports or feature requests: vigovlugt+draftgap@gmail.com"; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; color: Theme.muted; }
                        }
                    }
                }
            }
        }
    }
}
