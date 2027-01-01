slint::slint! {
    #[edition = "1.19"]
    import { ListView, Palette, ScrollView, Switch } from "std-widgets.slint";
    import "../assets/fonts/Oswald-VariableFont_wght.ttf";
    import "../assets/fonts/OpenSans-VariableFont_wdth,wght.ttf";

    global Theme {
        out property <string> display: "Oswald";
        out property <string> body: "Open Sans";
        out property <length> normal: 18px;
        out property <length> small: 16px;
        out property <length> heading: 22px;
        out property <length> analysis-value: 32px;
        out property <length> analysis-row: 48px;
        out property <length> analysis-number: 21px;
        out property <length> analysis-rate-width: 82px;
        out property <length> scaling-row: 40px;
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

        // Apply thresholds before display rounding.
        public pure function rating(rate: float) -> color {
            return rate < 0.45 ? #ff4e50 : rate < 0.485 ? #fcb1b2 : rate < 0.515 ? #fafafa
                : rate < 0.53 ? rgb(126, 164, 244) : rate < 0.55 ? #3273fa : rate >= 0.55 ? #ff9b00 : #fafafa;
        }
    }

    export struct Portrait { sheet: image, sx: int, sy: int, w: int, h: int }
    export struct RoleProb { slot: int, label: string }
    export struct Pick { hint-role: int, slot: int, key: string, name: string, role: string, icon: Portrait, art: image, hovering: bool, local-hover: bool, pinned: bool, roles: [RoleProb] }
    export struct Insight { title: string, message: string, direction: int, has-pair: bool, first: Pick, second: Pick, relation: string, headline: string, first-enemy: bool, second-enemy: bool }
    export struct HoverPair { name: string, icon: Portrait, effect: string, pick: Pick }
    export struct HoverHint { title: string, message: string, direction: int, relation: string, pairs: [HoverPair] }
    export struct PairMark { name: string, icon: Portrait, effect: string, exact: string, direction: int, value: float }
    export struct ScaleRole { pick: Pick, effect: string, direction: int }
    export struct ScalePoint { valid: bool, fraction: float, label: string, roles: [ScaleRole] }
    export struct Row { key: string, slot: int, pick: Pick, tier: string, delta: string, delta_value: float, rate: string, winrate: float, positive: bool, favorite: bool, unavailable: bool, banned: bool, champions: string, champions_wr: float, matchups: string, matchups_wr: float, duos: string, duos_wr: float, duo: PairMark, matchup: PairMark }

    export struct DamageMix { physical: float, magic: float, legend: string }
    export struct Metric { rate: string, winrate: float, title: string, value: string, direction: int, definition: string, available: bool, jump-target: int }
    export struct Reading { title: string, kind: string, adjusted: string, adjusted_wr: float, observed: string, observed_wr: float, has_observed: bool, risk_label: string, explanation: string }
    export struct Detail { first: Pick, second: Pick, relation: string, impact: Metric, reading: Reading }
    export struct Report { metrics: [Metric], base: Reading, insights: [HoverHint], insights-good: [HoverHint], insights-bad: [HoverHint], lines: [Detail], build: string, highlights: [Detail] }
    export struct ContributionRow { role: int, pick: Pick, base: string, base_wr: float, has_matchup: bool, matchup: string, matchup_wr: float, has_duo: bool, duo: string, duo_wr: float, total: string, total_wr: float, delta: string, delta_value: float }
    export struct ContributionFooter { valid: bool, label: string, base: string, base_wr: float, has_matchup: bool, matchup: string, matchup_wr: float, has_duo: bool, duo: string, duo_wr: float, total: string, total_wr: float, delta: string, delta_value: float }
    export struct ChampionRow { reading: Reading, role: int, pick: Pick, rate: string, winrate: float }
    export struct ChampionFooter { valid: bool, label: string, rate: string, winrate: float }
    export struct MatchupRow { ally-sample: Reading, enemy-sample: Reading, ally: Pick, opponent: Pick, has_sample: bool, ally_rate: string, ally_wr: float, opponent_rate: string, opponent_wr: float, winner: int }
    export struct MatchupFooter { valid: bool, label: string, ally_rate: string, ally_wr: float, opponent_rate: string, opponent_wr: float, winner: int }
    export struct DuoRow { reading: Reading, first: Pick, second: Pick, rate: string, winrate: float, has_sample: bool }
    export struct DuoFooter { valid: bool, label: string, rate: string, winrate: float }
    component Label inherits Text {
        color: Theme.text; font-size: Theme.normal; vertical-alignment: center;
        overflow: elide;
    }
    component Chip inherits Rectangle {
        in property <bool> enabled: true;
        opacity: enabled ? 1 : 0.45;
        in property <string> caption;
        in property <length> size: Theme.small;
        in property <bool> active;
        in property <color> accent: Theme.ally;
        callback press();
        out property <bool> hovered: hit.has-hover;
        height: 32px; min-width: 42px; border-radius: 5px;
        background: active ? accent.with-alpha(0.16) : hit.has-hover ? Theme.border : Theme.surface;
        animate background, border-color { duration: Theme.feedback; easing: ease-out; }
        border-width: 1px; border-color: active ? accent.with-alpha(0.6) : Theme.border;
        Label { text: root.caption; horizontal-alignment: center; font-size: root.size; color: root.active ? root.accent : Theme.text; }
        hit := TouchArea { enabled: root.enabled; mouse-cursor: pointer; clicked => { root.press(); } }
    }
    component SettingButton inherits FocusScope {
        in property <string> caption;
        in property <length> size: Theme.small;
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
            caption: root.caption; active: root.active; accent: root.accent; size: root.size; height: root.height;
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
                Avatar { width: 26px; height: 26px; icon: root.mark.icon;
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
        horizontal-stretch: 1; height: root.locked ? 40px : 39px;
        if !root.locked : RoleIcon {
            slot: root.slot; width: 21px; height: 21px; y: 1px; x: (parent.width - self.width) / 2;
            opacity: root.active ? 1 : 0.5;
        }
        if !root.locked : Label {
            y: 22px; height: 16px; width: parent.width; horizontal-alignment: center;
            text: root.label; font-size: 12px; color: root.active ? Theme.text : Theme.muted;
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
        height: 74px; horizontal-stretch: 1;
        background: Theme.primary; border-radius: 6px;
        Rectangle { x: 0px; width: 3px; background: root.accent; }
        VerticalLayout { alignment: center; spacing: 2px;
            Label { text: root.metric.title.to-uppercase(); horizontal-alignment: center; color: Theme.muted; font-size: Theme.small; }
            Label { text: root.metric.rate; horizontal-alignment: center; font-size: 28px; font-weight: 600; color: root.metric.available ? Theme.rating(root.metric.winrate) : Theme.muted; }
        }
    }
    component MetricIcon inherits Rectangle {
        in property <int> kind;
        in property <color> accent: Theme.ally;
        width: 36px; height: 36px; border-radius: 18px;
        background: root.accent.with-alpha(0.22);
        border-width: 1px; border-color: root.accent.with-alpha(0.65);
        Path {
            width: 21px; height: 21px; viewbox-width: 24; viewbox-height: 24;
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
        in property <bool> wide;
        in property <Metric> metric;
        in property <int> kind;
        in property <string> team-label;
        in property <color> accent: Theme.ally;
        callback jump(int);
        property <bool> clickable: root.metric.jump-target >= 0;
        enabled: root.clickable;
        height: 96px; horizontal-stretch: 1; preferred-width: 0px;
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
                if root.wide : VerticalLayout { alignment: center;
                    MetricIcon { kind: root.kind; accent: root.clickable ? root.accent : Theme.muted; }
                }
                VerticalLayout {
                    horizontal-stretch: 1; alignment: center; spacing: 0px;
                    HorizontalLayout {
                        spacing: 4px; height: 23px;
                        Label { text: root.team-label; font-size: 15px; font-weight: 700; color: root.clickable ? root.accent : Theme.muted; }
                        Label { horizontal-stretch: 1; text: root.metric.title.to-uppercase(); font-size: 16px; color: Theme.muted; }
                    }
                    Label {
                        height: 39px;
                        text: root.metric.rate;
                        font-size: Theme.analysis-value; font-weight: 700;
                        color: root.metric.available ? Theme.rating(root.metric.winrate) : Theme.muted;
                    }
                    Label {
                        height: 23px;
                        text: root.metric.definition;
                        font-family: Theme.body; font-size: 15px; color: Theme.muted;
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
        callback inspect(bool, Pick);
        height: 64px;
        card := Rectangle {
            height: parent.height - 6px; y: 0px;
            background: Theme.primary; border-radius: 6px; clip: true;
            border-width: 1px; border-color: Theme.border.with-alpha(0.5);
            property <color> tint: item.direction > 0 ? Theme.gain : item.direction < 0 ? Theme.loss : Theme.muted;
            Rectangle { x: 0px; width: 3px; background: card.tint; }
            if !item.has-pair : VerticalLayout { padding-left: 16px; padding-right: 12px; alignment: center;
                Label {
                    text: (item.message != "" ? item.message : item.title).to-uppercase();
                    font-size: 20px; font-weight: 700; font-italic: true;
                    color: card.tint; wrap: word-wrap;
                }
            }
            if item.has-pair : HorizontalLayout { padding-left: 14px; padding-right: 12px; spacing: 10px; alignment: start;
                Rectangle {
                    width: item.first.icon.w > 0 ? 40px : 72px;
                    if item.first.icon.w > 0 : VerticalLayout { alignment: center;
                        Avatar { width: 40px; height: 40px; icon: item.first.icon; border-width: 1px; border-color: Theme.border; }
                    }
                    if item.first.icon.w == 0 : Label {
                        text: item.first.name.to-uppercase(); font-size: 16px; font-weight: 700; color: Theme.text; horizontal-alignment: center;
                    }
                    TouchArea {
                        mouse-cursor: pointer;
                        accessible-role: button;
                        accessible-label: "Inspect " + item.first.name;
                        clicked => { root.inspect(item.first-enemy, item.first); }
                    }
                }
                Label {
                    horizontal-stretch: 0;
                    max-width: max(0px, card.width - 46px - (item.first.icon.w > 0 ? 40px : 72px) - (item.second.icon.w > 0 ? 40px : 72px));
                    text: item.headline.to-uppercase();
                    font-size: 19px; font-weight: 700; font-italic: true;
                    color: card.tint; wrap: word-wrap;
                }
                Rectangle {
                    width: item.second.icon.w > 0 ? 40px : 72px;
                    if item.second.icon.w > 0 : VerticalLayout { alignment: center;
                        Avatar { width: 40px; height: 40px; icon: item.second.icon; border-width: 1px; border-color: Theme.border; }
                    }
                    if item.second.icon.w == 0 : Label {
                        text: item.second.name.to-uppercase(); font-size: 16px; font-weight: 700; color: Theme.text; horizontal-alignment: center;
                    }
                    TouchArea {
                        mouse-cursor: pointer;
                        accessible-role: button;
                        accessible-label: "Inspect " + item.second.name;
                        clicked => { root.inspect(item.second-enemy, item.second); }
                    }
                }
            }
        }
    }
    component ReportPairChip inherits Rectangle {
        in property <HoverPair> pair;
        in property <color> tint;
        callback press();
        height: 30px; horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
        background: hit.has-hover ? Theme.surface : Theme.primary;
        border-radius: 5px; border-width: 1px; border-color: Theme.border.with-alpha(0.4);
        animate background { duration: Theme.feedback; easing: ease-out; }
        HorizontalLayout { padding-left: 6px; padding-right: 8px; spacing: 6px;
            if root.pair.icon.w > 0 : VerticalLayout { alignment: center;
                Avatar { width: 22px; height: 22px; icon: root.pair.icon; }
            }
            Label { horizontal-stretch: 1; text: root.pair.name; font-family: Theme.body; font-size: 14px; font-weight: 600; color: Theme.text; }
            Label { text: root.pair.effect; font-size: 15px; font-weight: 600; color: root.tint; }
        }
        hit := TouchArea { mouse-cursor: pointer; clicked => { root.press(); } }
    }
    component ReportHintGroup inherits Rectangle {
        in property <HoverHint> hint;
        callback pick-selected(string, Pick);
        property <color> tint: hint.direction > 0 ? Theme.gain : hint.direction < 0 ? Theme.loss : Theme.muted;
        Rectangle { x: 0px; width: 3px; border-radius: 2px; background: root.tint; }
        VerticalLayout { padding-left: 12px; padding-top: 2px; padding-bottom: 2px; spacing: 6px;
            Label {
                text: (hint.pairs.length == 0 && hint.message != ""
                    ? hint.title + " (" + hint.message + ")"
                    : hint.title).to-uppercase();
                font-size: 18px; font-weight: 700; font-italic: true; color: root.tint;
            }
            if hint.pairs.length > 0 : VerticalLayout { spacing: 5px;
                HorizontalLayout { spacing: 6px;
                    ReportPairChip { pair: hint.pairs[0]; tint: root.tint; press => { root.pick-selected(hint.relation, hint.pairs[0].pick); } }
                    if hint.pairs.length > 1 : ReportPairChip { pair: hint.pairs[1]; tint: root.tint; press => { root.pick-selected(hint.relation, hint.pairs[1].pick); } }
                    if hint.pairs.length == 1 : Rectangle { horizontal-stretch: 1; preferred-width: 0px; }
                }
                if hint.pairs.length > 2 : HorizontalLayout { spacing: 6px;
                    ReportPairChip { pair: hint.pairs[2]; tint: root.tint; press => { root.pick-selected(hint.relation, hint.pairs[2].pick); } }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; }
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
                font-size: 17px; font-weight: 600;
                color: root.active-column == root.column || hit.has-hover || root.has-focus ? Theme.gold : Theme.muted;
            }
            if root.active-column == root.column : Label {
                x: parent.width - 10px; y: 0px; width: 10px; height: parent.height;
                text: root.descending ? "▼" : "▲";
                font-size: 10px;
                horizontal-alignment: right;
                color: Theme.gold;
            }
            hit := TouchArea { mouse-cursor: pointer; clicked => { root.focus(); root.sort(root.column); } }
        }
    }
    component OverviewHeading inherits HorizontalLayout {
        in property <string> title;
        in property <bool> has-more;
        in-out property <bool> expanded;
        height: 42px; spacing: 8px;
        Label { text: root.title; font-size: 25px; font-weight: 600; horizontal-stretch: 1; }
        @children
        if root.has-more : SettingButton {
            size: Theme.normal; width: 104px; caption: root.expanded ? "Show less" : "Show all";
            accessible-label: self.caption + " · " + root.title;
            press => { root.expanded = !root.expanded; }
        }
    }
    component ContributionTable inherits Rectangle {
        in property <[ContributionRow]> rows;
        in property <bool> expanded: true;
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
            HorizontalLayout { height: 38px; padding-left: 8px; padding-right: 8px; spacing: 5px;
                TableSortHeader { width: 46px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "CHAMPION"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                if root.show-base : TableSortHeader { width: 74px; caption: "BASE"; column: 2; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 80px; caption: "MATCHUP"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 74px; caption: "DUO"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 78px; caption: "TOTAL"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 94px; caption: "Δ (pp)"; column: 6; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "No picks on this team yet."; font-family: Theme.body; font-size: Theme.analysis-number; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                visible: root.expanded || i < 3;
                height: self.visible ? Theme.analysis-row : 0px; background: row-hit.has-hover ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    VerticalLayout { width: 46px; alignment: center; RoleIcon { slot: row.role; width: 36px; height: 36px; } }
                    HorizontalLayout { horizontal-stretch: 1; spacing: 5px;
                        VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: row.pick.icon; } }
                        Label { text: row.pick.name.to-uppercase(); font-size: Theme.analysis-number; }
                    }
                    if root.show-base : Label { width: 74px; text: row.base; horizontal-alignment: right; font-size: Theme.analysis-number; color: Theme.rating(row.base_wr); }
                    Label { width: 80px; text: row.has_matchup ? row.matchup : "—"; horizontal-alignment: right; font-size: Theme.analysis-number; color: row.has_matchup ? Theme.rating(row.matchup_wr) : Theme.muted; }
                    Label { width: 74px; text: row.has_duo ? row.duo : "—"; horizontal-alignment: right; font-size: Theme.analysis-number; color: row.has_duo ? Theme.rating(row.duo_wr) : Theme.muted; }
                    Label { width: 78px; text: row.total; horizontal-alignment: right; font-size: Theme.analysis-number; font-weight: 600; color: Theme.rating(row.total_wr); }
                    Label { width: 94px; text: row.delta; horizontal-alignment: right; font-size: Theme.analysis-number; font-weight: 600; color: row.delta_value > 0.00005 ? Theme.gain : row.delta_value < -0.00005 ? Theme.loss : Theme.muted; }
                }
                row-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.pick); } }
            }
            if root.footer.valid : Rectangle {
                height: 44px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Label { horizontal-stretch: 1; preferred-width: 0px; text: root.footer.label + " (" + root.rows.length + ")"; font-size: 19px; font-weight: 700; color: Theme.secondary; }
                    if root.show-base : Label { width: 74px; text: root.footer.base; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: Theme.rating(root.footer.base_wr); }
                    Label { width: 80px; text: root.footer.has_matchup ? root.footer.matchup : "—"; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: root.footer.has_matchup ? Theme.rating(root.footer.matchup_wr) : Theme.muted; }
                    Label { width: 74px; text: root.footer.has_duo ? root.footer.duo : "—"; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: root.footer.has_duo ? Theme.rating(root.footer.duo_wr) : Theme.muted; }
                    Label { width: 78px; text: root.footer.total; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: Theme.rating(root.footer.total_wr); }
                    Label { width: 94px; text: root.footer.delta; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: root.footer.delta_value > 0.00005 ? Theme.gain : root.footer.delta_value < -0.00005 ? Theme.loss : Theme.muted; }
                }
            }
        }
    }
    component ChampionTable inherits Rectangle {
        in property <[ChampionRow]> rows;
        in property <bool> expanded: true;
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
            HorizontalLayout { height: 38px; padding-left: 8px; padding-right: 8px; spacing: 6px;
                TableSortHeader { width: 46px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "CHAMPION"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: Theme.analysis-rate-width; caption: "WINRATE"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "No picks on this team yet."; font-family: Theme.body; font-size: Theme.analysis-number; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                visible: root.expanded || i < 3;
                height: self.visible ? Theme.analysis-row : 0px; background: (id-hit.has-hover || rate-hit.has-hover) ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 6px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 6px;
                            VerticalLayout { width: 46px; alignment: center; RoleIcon { slot: row.role; width: 36px; height: 36px; } }
                            VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: row.pick.icon; } }
                            Label { text: row.pick.name.to-uppercase(); font-size: Theme.analysis-number; }
                        }
                        id-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.pick); } }
                    }
                    Rectangle { width: Theme.analysis-rate-width;
                        HorizontalLayout { spacing: 6px;
                            Label { width: Theme.analysis-rate-width; text: row.rate; horizontal-alignment: right; font-size: Theme.analysis-number; color: Theme.rating(row.winrate); }
                        }
                        rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.reading); } }
                    }
                }
            }
            if root.footer.valid : Rectangle {
                height: 44px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 6px;
                    Label { horizontal-stretch: 1; preferred-width: 0px; text: root.footer.label + " (" + root.rows.length + ")"; font-size: 19px; font-weight: 700; color: Theme.secondary; }
                    Label { width: Theme.analysis-rate-width; text: root.footer.rate; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: Theme.rating(root.footer.winrate); }
                }
            }
        }
    }
    component MatchupTable inherits Rectangle {
        in property <[MatchupRow]> rows;
        in property <bool> expanded: true;
        in property <MatchupFooter> footer;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        callback inspect(bool, Pick);
        callback decompose(Reading);
        callback sort(int);
        background: Theme.primary; border-radius: 6px;
        VerticalLayout {
            spacing: 0px;
            HorizontalLayout { height: 38px; padding-left: 8px; padding-right: 8px; spacing: 5px;
                TableSortHeader { width: 46px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "ALLY"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: Theme.analysis-rate-width; caption: "WINRATE"; column: 3; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 46px; caption: "EDGE"; column: 4; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 46px; caption: "ROLE"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "OPPONENT"; column: 6; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: Theme.analysis-rate-width; caption: "WINRATE"; column: 7; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "No matchups in this view yet. Add picks on both teams or switch to ALL."; font-family: Theme.body; font-size: Theme.analysis-number; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                visible: root.expanded || i < 3;
                height: self.visible ? Theme.analysis-row : 0px; background: (ally-hit.has-hover || ally-rate-hit.has-hover || opp-hit.has-hover || opp-rate-hit.has-hover) ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 46px; alignment: center; RoleIcon { slot: row.ally.slot; width: 36px; height: 36px; } }
                            VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: row.ally.icon; } }
                            Label { text: row.ally.name.to-uppercase(); font-size: Theme.analysis-number; }
                        }
                        ally-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(false, row.ally); } }
                    }
                    Rectangle { width: Theme.analysis-rate-width;
                        HorizontalLayout { spacing: 5px;
                            Label { width: Theme.analysis-rate-width; text: row.has_sample ? row.ally_rate : "—"; horizontal-alignment: right; font-size: Theme.analysis-number; color: row.has_sample ? Theme.rating(row.ally_wr) : Theme.muted; }
                        }
                        ally-rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.ally-sample); } }
                    }
                    Label { width: 46px; text: row.winner > 0 ? "◀" : row.winner < 0 ? "▶" : "—"; horizontal-alignment: center; color: row.winner > 0 ? Theme.ally : row.winner < 0 ? Theme.opponent : Theme.muted; }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 46px; alignment: center; RoleIcon { slot: row.opponent.slot; width: 36px; height: 36px; } }
                            VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: row.opponent.icon; } }
                            Label { text: row.opponent.name.to-uppercase(); font-size: Theme.analysis-number; }
                        }
                        opp-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(true, row.opponent); } }
                    }
                    Rectangle { width: Theme.analysis-rate-width;
                        Label { text: row.has_sample ? row.opponent_rate : "—"; horizontal-alignment: right; font-size: Theme.analysis-number; color: row.has_sample ? Theme.rating(row.opponent_wr) : Theme.muted; }
                        opp-rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.enemy-sample); } }
                    }
                }
            }
            if root.footer.valid : Rectangle {
                height: 44px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Label { horizontal-stretch: 1; preferred-width: 0px; text: root.footer.label + " (" + root.rows.length + ")"; font-size: 19px; font-weight: 700; color: Theme.secondary; }
                    Label { width: Theme.analysis-rate-width; text: root.footer.ally_rate; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: Theme.rating(root.footer.ally_wr); }
                    Label { width: 46px; text: root.footer.winner > 0 ? "◀" : root.footer.winner < 0 ? "▶" : "—"; horizontal-alignment: center; color: root.footer.winner > 0 ? Theme.ally : root.footer.winner < 0 ? Theme.opponent : Theme.muted; }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px; }
                    Label { width: Theme.analysis-rate-width; text: root.footer.opponent_rate; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: Theme.rating(root.footer.opponent_wr); }
                }
            }
        }
    }
    component DuoTable inherits Rectangle {
        in property <[DuoRow]> rows;
        in property <bool> expanded: true;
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
            HorizontalLayout { height: 38px; padding-left: 8px; padding-right: 8px; spacing: 5px;
                TableSortHeader { width: 46px; caption: "ROLE"; column: 0; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "CHAMPION"; column: 1; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: 46px; caption: "ROLE"; column: 2; active-column: root.sort-column; descending: root.sort-descending; align-center: true; sort(c) => { root.sort(c); } }
                TableSortHeader { horizontal-stretch: 1; caption: "PARTNER"; column: 3; active-column: root.sort-column; descending: root.sort-descending; sort(c) => { root.sort(c); } }
                TableSortHeader { width: Theme.analysis-rate-width; caption: "WINRATE"; column: 5; active-column: root.sort-column; descending: root.sort-descending; align-right: true; sort(c) => { root.sort(c); } }
            }
            if root.rows.length == 0 : Rectangle {
                height: 40px;
                Label { x: 10px; width: parent.width - 20px; text: "Pick at least two champions on this team to see duo synergy."; font-family: Theme.body; font-size: Theme.analysis-number; color: Theme.muted; }
            }
            for row[i] in root.rows : Rectangle {
                visible: root.expanded || i < 3;
                height: self.visible ? Theme.analysis-row : 0px; background: (first-hit.has-hover || second-hit.has-hover || rate-hit.has-hover) ? Theme.surface : mod(i, 2) == 0 ? Theme.background : transparent;
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 46px; alignment: center; RoleIcon { slot: row.first.slot; width: 36px; height: 36px; } }
                            VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: row.first.icon; } }
                            Label { text: row.first.name.to-uppercase(); font-size: Theme.analysis-number; }
                        }
                        first-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.first); } }
                    }
                    Rectangle { horizontal-stretch: 1; preferred-width: 0px; min-width: 0px;
                        HorizontalLayout { spacing: 5px;
                            VerticalLayout { width: 46px; alignment: center; RoleIcon { slot: row.second.slot; width: 36px; height: 36px; } }
                            VerticalLayout { alignment: center; Avatar { width: 36px; height: 36px; icon: row.second.icon; } }
                            Label { text: row.second.name.to-uppercase(); font-size: Theme.analysis-number; }
                        }
                        second-hit := TouchArea { mouse-cursor: pointer; clicked => { root.inspect(row.second); } }
                    }
                    Rectangle { width: Theme.analysis-rate-width;
                        HorizontalLayout { spacing: 5px;
                            Label { width: Theme.analysis-rate-width; text: row.has_sample ? row.rate : "—"; horizontal-alignment: right; font-size: Theme.analysis-number; color: row.has_sample ? Theme.rating(row.winrate) : Theme.muted; }
                        }
                        rate-hit := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(row.reading); } }
                    }
                }
            }
            if root.footer.valid : Rectangle {
                height: 44px; background: Theme.panel;
                Rectangle { y: 0px; height: 1px; background: Theme.border; }
                HorizontalLayout { padding-left: 8px; padding-right: 8px; spacing: 5px;
                    Label { horizontal-stretch: 1; preferred-width: 0px; text: root.footer.label + " (" + root.rows.length + ")"; font-size: 19px; font-weight: 700; color: Theme.secondary; }
                    Label { width: Theme.analysis-rate-width; text: root.footer.rate; horizontal-alignment: right; font-size: 19px; font-weight: 700; color: Theme.rating(root.footer.winrate); }
                }
            }
        }
    }
    component ScalingTeam inherits VerticalLayout {
        in property <ScalePoint> point;
        horizontal-stretch: 1; preferred-width: 0px; alignment: start;
        if root.point.roles.length == 0 : Label { height: Theme.scaling-row; text: "No picks"; color: Theme.muted; font-size: Theme.normal; }
        for row[i] in root.point.roles : Rectangle {
            height: Theme.scaling-row; background: mod(i, 2) == 0 ? Theme.background : transparent;
            HorizontalLayout { padding-left: 4px; padding-right: 4px; spacing: 5px;
                VerticalLayout { alignment: center; RoleIcon { slot: row.pick.slot; width: 30px; height: 30px; accessible-label: row.pick.role; } }
                if row.pick.icon.w > 0 : VerticalLayout { alignment: center; Avatar { width: 34px; height: 34px; icon: row.pick.icon; } }
                Label { horizontal-stretch: 1; text: row.pick.name; font-family: Theme.body; font-size: 17px; }
                Label { text: row.effect; color: row.direction > 0 ? Theme.gain : row.direction < 0 ? Theme.loss : Theme.muted; font-size: 20px; font-weight: 600; }
            }
        }
    }
    component ScalingChart inherits Rectangle {
        in property <string> takeaway;
        in property <string> draft-context: "Actual draft";
        in-out property <bool> champions;
        callback reveal-champions(bool);
        in property <[ScalePoint]> ally-curve;
        in property <[ScalePoint]> enemy-curve;
        in property <int> scale-span: 5;
        in-out property <int> bucket;
        property <int> hover: -1;
        property <int> shown: hover < 0 ? bucket : hover;
        property <[string]> periods: ["0–20", "20–25", "25–30", "30–35", "35+"];
        property <length> summary-height: root.height - (champions ? 5 * Theme.scaling-row + 42px : 0px);
        pure function value(point: ScalePoint) -> string {
            return point.valid ? point.label : point.roles.length == 0 ? "No picks" : "Missing data";
        }
        function select(index: int) { root.hover = -1; root.bucket = clamp(index, 0, 4); }
        background: Theme.primary; border-radius: 6px; border-width: 1px;
        border-color: slider.has-focus ? Theme.secondary : transparent;
        slider := FocusScope {
            accessible-role: AccessibleRole.slider;
            accessible-label: "Scaling by game length in minutes · " + root.draft-context;
            accessible-value: root.periods[root.shown] + " min · Ally " + root.value(root.ally-curve[root.shown]) + " · Opponent " + root.value(root.enemy-curve[root.shown]);
            accessible-action-increment => { root.select(root.bucket + 1); }
            accessible-action-decrement => { root.select(root.bucket - 1); }
            key-pressed(event) => {
                if event.text == Key.LeftArrow { root.select(root.bucket - 1); }
                else if event.text == Key.RightArrow { root.select(root.bucket + 1); }
                else if event.text == Key.Home { root.select(0); }
                else if event.text == Key.End { root.select(4); }
                else if event.text == Key.Return || event.text == " " { root.select(root.shown); }
                else { return reject; }
                return accept;
            }
        }
        HorizontalLayout { x: 12px; y: 8px; height: 42px; width: root.width - 24px; spacing: 10px;
            Label { text: "SCALING"; font-weight: 700; font-size: 20px; }
            Label { horizontal-stretch: 1; text: root.draft-context; color: Theme.secondary; font-size: 20px; }
            SettingButton {
                width: 178px; size: Theme.normal; caption: root.champions ? "Hide champions" : "Show champions";
                active: root.champions;
                press => { root.champions = !root.champions; root.reveal-champions(root.champions); }
            }
        }
        Label { x: 12px; y: 54px; width: root.width - 24px; height: 34px; font-size: 20px; font-weight: 600;
            text: root.takeaway != "" ? root.takeaway : "Compare each team with its usual strength across game lengths.";
        }
        HorizontalLayout { x: 12px; y: 90px; width: root.width - 24px; height: 38px; spacing: 8px;
            Label { horizontal-stretch: 1; text: "ALLY  ·  " + root.value(root.ally-curve[root.shown]); color: Theme.ally; font-size: 26px; font-weight: 700; }
            Label { text: root.periods[root.shown] + " MIN"; font-size: 19px; font-weight: 600; }
            Label { horizontal-stretch: 1; horizontal-alignment: right; text: "OPPONENT  ·  " + root.value(root.enemy-curve[root.shown]); color: Theme.opponent; font-size: 26px; font-weight: 700; }
        }
        plot := Rectangle {
            x: 78px; y: 148px; width: parent.width - 96px; height: root.summary-height - 278px;
            for period in 5 : Rectangle {
                x: period * plot.width / 5; y: -5px; width: plot.width / 5; height: plot.height + 60px;
                background: root.shown == period ? Theme.surface : transparent;
                if root.bucket == period : Rectangle { y: parent.height - 2px; height: 2px; background: Theme.secondary; }
                TouchArea {
                    mouse-cursor: pointer;
                    changed has-hover => {
                        if self.has-hover { root.hover = period; }
                        else if root.hover == period { root.hover = -1; }
                    }
                    clicked => { slider.focus(); root.select(period); }
                }
            }
            for n[i] in [1,0,-1] : Rectangle {
                x: 0px; y: plot.height * i / 2; height: 1px; width: plot.width;
                background: i == 1 ? Theme.secondary : Theme.border;
                Label { x: -74px; y: -15px; height: 30px; width: 64px; font-size: Theme.heading; horizontal-alignment: right; color: i == 1 ? Theme.text : Theme.muted; text: (50 + root.scale-span * n) + "%"; }
            }
            for duration[i] in root.periods : Rectangle {
                x: (i + 0.5) * plot.width / 5; y: 0px; width: 1px; height: plot.height; background: Theme.border;
                Label { width: 86px; x: -43px; y: plot.height + 5px; height: 26px; font-size: 20px; horizontal-alignment: center; text: duration; color: Theme.muted; }
                if !root.ally-curve[i].valid || !root.enemy-curve[i].valid : Label {
                    width: plot.width / 5; x: -self.width / 2; y: plot.height + 31px; height: 28px;
                    font-size: 17px; horizontal-alignment: center; color: Theme.muted;
                    text: !root.ally-curve[i].valid && !root.enemy-curve[i].valid ? "Both —" : root.ally-curve[i].valid ? "Opponent —" : "Ally —";
                }
            }
            Curve { points: root.ally-curve; tint: Theme.ally; }
            Curve { points: root.enemy-curve; tint: Theme.opponent; }
        }
        Label { x: 12px; y: root.summary-height - 68px; width: root.width - 24px; height: 28px; font-size: 19px;
            text: "50% = usual strength for these roles (30 days), not win probability.";
        }
        Label { x: 12px; y: root.summary-height - 38px; width: root.width - 24px; height: 28px; color: Theme.muted; font-size: 17px;
            text: "Click or use ← / → to select · — = no picks or missing sample";
        }
        if root.champions : VerticalLayout { x: 12px; y: root.summary-height; width: root.width - 24px; height: 5 * Theme.scaling-row + 34px;
            HorizontalLayout { height: 34px;
                Label { text: "ALLY"; color: Theme.ally; font-size: 19px; font-weight: 700; }
                Label { horizontal-stretch: 1; horizontal-alignment: center; font-size: 17px; color: Theme.muted;
                    text: root.periods[root.shown] + " min · Points from 50% · Totals use ratings"; }
                Label { text: "OPPONENT"; color: Theme.opponent; font-size: 19px; font-weight: 700; }
            }
            HorizontalLayout { height: 5 * Theme.scaling-row; spacing: 16px;
                ScalingTeam { point: root.ally-curve[root.shown]; }
                ScalingTeam { point: root.enemy-curve[root.shown]; }
            }
        }
    }
    component AnalysisTab inherits FocusScope {
        in property <color> accent: Theme.secondary;
        in property <string> caption;
        in property <bool> active;
        in property <length> size: Theme.heading;
        callback press();
        key-pressed(event) => {
            if event.text != Key.Return && event.text != " " { return reject; }
            if !event.repeat { root.press(); }
            return accept;
        }
        FlatAction {
            caption: root.caption; active: root.active; size: root.size;
            background: self.hovered || root.has-focus ? Theme.surface : transparent;
            press => { root.focus(); root.press(); }
            Rectangle { y: parent.height - self.height; height: root.active ? 3px : 1px; background: root.active ? root.accent : Theme.border; }
        }
    }
    component Identity inherits Rectangle {
        in property <Pick> pick;
        HorizontalLayout {
            spacing: 7px;
            VerticalLayout { alignment: center; RoleIcon { slot: root.pick.slot; width: 26px; height: 26px; accessible-label: root.pick.role; } }
            VerticalLayout { alignment: center; Avatar { width: 44px; height: 44px; icon: root.pick.icon; } }
            Label { text: root.pick.name.to-uppercase(); font-size: Theme.heading; }
            Label { width: 64px; text: root.pick.role; color: Theme.muted; font-size: Theme.small; }
        }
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
            font-size: root.cell-width <= 58px ? 18px : 20px;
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
        out property <bool> show-base: root.show-advanced && self.width >= 685px;
        in property <bool> show-advanced: false;
        in property <int> sort-column: -1;
        in property <bool> sort-descending: true;
        callback sort(int);
        property <bool> compact: self.width < 750px;
        property <length> number-size: compact ? 21px : 24px;
        spacing: compact ? 5px : 6px;
        Label { width: 34px; horizontal-alignment: center; font-size: 26px;
            text: root.header ? "" : root.entry.favorite ? "★" : "☆";
            opacity: root.entry.favorite || root.reveal ? 1 : 0;
            color: root.entry.favorite || root.star-hover ? Theme.gold : Theme.muted;
            animate opacity, color { duration: Theme.feedback; easing: ease-out; }
        }
        Rectangle { width: 50px;
            if root.header : SortHeader { caption: "ROLE"; column: 1; active-column: root.sort-column; descending: root.sort-descending; align-center: true; cell-width: parent.width; sort(column) => { root.sort(column); } }
            if !root.header : RoleIcon { slot: root.entry.slot; width: 36px; height: 36px; accessible-label: root.entry.pick.role; }
        }
        Rectangle { horizontal-stretch: 1;
            if root.header : Rectangle {
                SortHeader { x: 0px; caption: "CHAMPION"; column: 2; active-column: root.sort-column; descending: root.sort-descending; cell-width: parent.width; sort(column) => { root.sort(column); } }
            }
            if !root.header : Avatar { x: 0px; width: 44px; height: 44px; icon: root.entry.pick.icon; }
            if !root.header : Rectangle {
                x: 52px; width: parent.width - self.x;
                name := Label { x: 0px; width: min(self.preferred-width, parent.width - 35px);
                    text: root.entry.pick.name.to-uppercase(); font-size: root.compact ? 21px : 24px;
                }
                Label { x: name.width + 6px; width: 29px; text: root.entry.tier;
                    font-size: root.compact ? 24px : 28px; font-weight: 800; font-italic: true;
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
        if root.header : SortHeader { caption: "DELTA"; column: 7; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 70px; sort(column) => { root.sort(column); } }
        if !root.header : Label { width: 70px; text: root.entry.delta; horizontal-alignment: right; color: root.entry.positive ? Theme.gain : Theme.loss; font-size: 19px; }
        if root.header : SortHeader { caption: "WINRATE"; column: 8; active-column: root.sort-column; descending: root.sort-descending; align-right: true; cell-width: 80px; sort(column) => { root.sort(column); } }
        if !root.header : Label { width: 80px; text: root.entry.rate; horizontal-alignment: right; color: Theme.rating(root.entry.winrate); font-size: root.number-size; }
    }
    component ChampionCard inherits Rectangle {
        in property <Pick> pick;
        in property <int> slot;
        in property <bool> live;
        in property <bool> selected;
        in property <color> accent;
        in property <bool> lock-in-visible;
        in property <bool> lock-in-enabled;
        in property <bool> lock-in-busy;
        callback choose();
        callback inspect();
        callback remove();
        callback stats();
        callback lock_role(int);
        callback options();
        callback lock-in();
        property <bool> filled: pick.key != "";
        property <bool> locked: root.pick.pinned && !root.live && root.pick.roles.length == 1;
        property <bool> show-lock-in: root.live && root.pick.local-hover && root.lock-in-visible;
        property <bool> lock-hover: root.show-lock-in && (area.has-hover || lock-hit.has-hover);
        out property <bool> show-actions: root.filled && !root.show-lock-in && (area.has-hover || build.hovered || remove-button.hovered || more.hovered);
        out property <bool> shortcut-active: root.show-actions && !root.pick.hovering;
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
            x: 8px; y: parent.height - self.height - 6px; width: 40px; height: 40px; icon: root.pick.icon;
        }
        if root.show-lock-in : Rectangle {
            background: root.lock-hover ? #14141455 : #14141438;
        }
        Rectangle { y: 0px; height: 2px; background: root.selected ? root.accent : Theme.border;
            animate background { duration: Theme.feedback; easing: ease-out; }
        }
        Label {
            x: 8px; y: 4px; height: 34px; width: parent.width - (more.visible ? 38px : 16px);
            text: root.filled ? root.pick.name.to-uppercase() : "PICK " + (root.slot + 1);
            font-size: parent.width < 190px ? 23px : 26px;
        }
        area := TouchArea {
            mouse-cursor: pointer;
            clicked => { if root.filled && !root.pick.hovering { root.inspect(); } else { root.choose(); } }
        }
        if root.filled : Rectangle {
            x: parent.width - self.width - 2px; y: parent.height - self.height - 2px;
            width: root.locked ? 42px : min(root.width - 56px, root.pick.roles.length * 32px); height: root.locked ? 40px : 39px;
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
            horizontal-alignment: left; font-size: 13px;
            text: root.pick.hovering ? "HOVER" : "SET";
            color: root.pick.hovering ? Theme.gold : Theme.text;
        }
        Rectangle {
            visible: root.show-lock-in;
            property <bool> enlarged: root.lock-hover && root.lock-in-enabled;
            width: self.enlarged ? min(parent.width - 14px, 158px) : min(parent.width - 28px, 134px);
            height: self.enlarged ? min(parent.height - 16px, 50px) : min(parent.height - 30px, 40px);
            x: (parent.width - self.width) / 2;
            y: (parent.height - self.height) / 2;
            border-radius: 5px;
            border-width: 1px;
            opacity: root.lock-hover ? 1 : (root.lock-in-enabled ? 0.92 : 0.72);
            background: !root.lock-in-enabled ? #141414cc : lock-hit.has-hover ? Theme.ally.with-alpha(0.88) : root.lock-hover ? #1a2d4ee6 : #141414cc;
            border-color: !root.lock-in-enabled ? Theme.border : root.lock-hover ? Theme.ally : Theme.ally.with-alpha(0.7);
            VerticalLayout { alignment: center; spacing: 0px;
                Label {
                    text: root.lock-in-busy ? "LOCKING…" : "LOCK IN";
                    horizontal-alignment: center;
                    font-size: parent.width < 130px ? 18px : root.lock-hover && root.lock-in-enabled ? 22px : 19px;
                    font-weight: 600;
                    color: root.lock-in-enabled ? Theme.text : Theme.muted;
                }
                if !root.lock-in-enabled && !root.lock-in-busy : Label {
                    text: "Waiting for turn";
                    horizontal-alignment: center;
                    font-family: Theme.body;
                    font-size: 11px;
                    color: Theme.muted;
                }
            }
            lock-hit := TouchArea {
                enabled: root.show-lock-in;
                mouse-cursor: root.lock-in-enabled ? pointer : default;
                clicked => { if root.lock-in-enabled { root.lock-in(); } }
            }
        }
        build := FlatAction {
            visible: root.filled && !root.show-lock-in; opacity: root.show-actions ? 1 : 0;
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
        in property <bool> lock-in-visible;
        in property <bool> lock-in-enabled;
        in property <bool> lock-in-busy;
        callback choose(int);
        callback inspect(Pick);
        callback remove(int);
        callback stats(int);
        callback lock_role(int, int);
        callback options(int, int);
        callback hover(int, bool);
        callback lock-in();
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
                Label { text: root.heading; font-size: root.width < 195px ? 34px : 40px; height: 48px; horizontal-alignment: center; }
                Label {
                    // Keep the exact Rust-formatted result at rest, including the loading placeholder.
                    text: root.displayed == root.winrate || root.rate == "—" ? root.rate : root.intermediate-rate(root.displayed);
                    font-size: 43px; height: 48px; color: Theme.rating(root.winrate); horizontal-alignment: center;
                    animate color { duration: 500ms; easing: ease-out; }
                }
                if root.mix.legend != "" : Label { text: root.mix.legend; font-size: root.width < 190px ? 11px : 13px; height: 18px; color: #cccdd5; horizontal-alignment: center; }
            }
            // Keep pointer state on the display position when live role assignments change.
            for i in 5 : ChampionCard {
                property <int> scoring-role: root.order[i];
                pick: root.picks[self.scoring-role]; slot: i; live: root.live; selected: root.selected == i; accent: root.accent;
                lock-in-visible: root.lock-in-visible; lock-in-enabled: root.lock-in-enabled; lock-in-busy: root.lock-in-busy;
                choose => { root.choose(i); } inspect => { root.inspect(self.pick); }
                remove => { root.remove(self.scoring-role); } stats => { root.stats(self.scoring-role); }
                lock_role(target) => { root.lock_role(self.scoring-role, target); }
                options => { root.options(self.scoring-role, i); }
                lock-in => { root.lock-in(); }
                changed shortcut-active => { root.hover(i, self.shortcut-active); }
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
    export component DraftWindow inherits Window {
        init => { Palette.color-scheme = ColorScheme.dark; keys.focus(); }
        forward-focus: keys;
        in-out property <int> selected-row: -1;
        in-out property <int> scroll-request;
        in-out property <int> center-scroll-request;
        out property <length> draft-scroll-y;
        out property <length> draft-viewport-height;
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
        property <bool> restore-search;
        out property <bool> draft-search-focused;
        public function focus-search() { root.search-request += 1; }
        public function focus-draft() { keys.focus(); }
        property <int> menu-index;
        property <int> menu-count: root.sites.length + (root.windows-desktop ? 4 : 3);
        in-out property <string> update-status;
        in-out property <bool> update-offered;
        in property <bool> update-blocked: true;
        in-out property <int> update-job;
        in-out property <bool> update-working;
        changed update-blocked => { if root.update-blocked && root.update-working { root.dismiss-update(); } }
        callback check-update();
        callback install-update();
        callback dismiss-update();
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
            else if index == root.sites.length + 1 { root.open-link("https://leagueofitems.com"); }
            else if index == root.sites.length + 2 { root.shortcuts-open = true; keys.focus(); }
            else { root.check-update(); }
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
        title: "OxideDraft  •  Draft"; background: Theme.background;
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
                root.hover-note = row.pick.name + (row.unavailable ? " · Not pickable" : "") + (row.banned ? " · Banned" : "") + " · Δ " + row.delta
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
        out property <bool> report-expanded;
        property <int> report-index: -1;
        property <[Detail]> report-lines: root.report-expanded || root.report.highlights.length == 0 ? root.report.lines : root.report.highlights;
        public function toggle-report-lines() {
            if root.report.highlights.length > 0 { root.report-index = -1; root.report-expanded = !root.report-expanded; }
        }
        out property <Reading> reading;
        function begin-modal() {
            if !root.report-open && !root.reading-open {
                root.report-search = root.draft-search-focused || (root.card-menu && root.restore-search);
                root.hint-index = -1; root.hover-note = "";
                // The modal shortcut guard consumes keys; keep the analysis control focused for Escape.
                if !root.analysis { keys.focus(); }
            }
        }
        public function decompose(sample: Reading) {
            root.begin-modal(); root.reading = sample; root.reading-open = true;
        }
        function follow(enemy: bool, pick: Pick) {
            root.report-index = -1; root.report-expanded = false;
            root.report-pick = pick; root.report-enemy = enemy;
            root.report = root.load-report(enemy, pick, root.trial-enemy, root.trial-pick);
            root.report-open = true;
        }
        public function refresh-report(enemy: bool, pick: Pick, updated: Report) {
            if !root.report-open { return; }
            root.report-enemy = enemy;
            root.report-pick = pick;
            root.report-index = -1; root.report = updated;
        }
        public function close-reading() {
            root.reading-open = false;
        }
        public function inspect(enemy: bool, pick: Pick, trial: bool) {
            root.begin-modal();
            root.trial-enemy = trial ? enemy : root.opponent;
            root.trial-pick = trial ? pick : { key: "" };
            root.follow(enemy, pick);
        }
        public function close-reports() {
            if !root.report-open && !root.reading-open { return; }
            root.reading-open = false; root.report-open = false;
            if !root.analysis { if root.report-search { root.focus-search(); } else { keys.focus(); } }
        }
        function dismiss() {
            if root.reading-open && root.report-open { root.reading-open = false; }
            else { root.close-reports(); }
        }
        in property <[ScalePoint]> ally-curve;
        in property <[ScalePoint]> enemy-curve;
        in-out property <int> scale-bucket: 2;
        in-out property <bool> scale-champions: false;
        in property <string> scale-takeaway;
        in property <int> scale-span: 5;
        in property <DamageMix> ally-mix;
        in property <DamageMix> enemy-mix;
        in property <[Metric]> metrics;
        in property <[Metric]> ally-summary;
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
        out property <length> overview-overflow;
        in-out property <bool> expanded-insights;
        in-out property <bool> expanded-matchups;
        in-out property <bool> expanded-duos;
        in-out property <bool> expanded-champions;
        in-out property <bool> expanded-contributions;
        in property <[Insight]> insights-good;
        in property <[Insight]> insights-bad;
        in property <int> dodge-state;
        in property <string> dodge-title;
        in property <string> dodge-message;
        in-out property <bool> analyze-hovers: false;
        in-out property <bool> auto-minimize;
        in-out property <bool> auto-open-on-turn: true;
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
        in property <string> save-error;
        in property <int> import-count;
        in-out property <bool> offer-import;
        in-out property <int> imported-count;
        function dismiss-import() { root.offer-import = false; root.imported-count = 0; }
        callback save-settings();
        callback import-favorites();
        callback open-link(string);
        callback favorite(string,int);
        in-out property <bool> analysis;
        callback lock_role(bool, int, int);
        callback hint-role(bool, int, int);
        in-out property <int> category: -1;
        in-out property <bool> head-to-head: true;
        property <color> team-color: root.opponent ? Theme.opponent : Theme.ally;
        function show-category(index: int) {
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
            root.inspect(root.opponent, row.pick, true);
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
        in property <bool> can-hover;
        in property <bool> lock-in-visible;
        in property <bool> lock-in-enabled;
        in property <bool> lock-in-busy;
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
        callback hover-live(string,int);
        callback lock-in();
        callback remove(bool,int);
        callback reset();
        callback reset-team(bool);
        in-out property <bool> card-menu;
        property <bool> hovered-enemy;
        property <int> hovered-position: -1;
        function hover-card(enemy: bool, position: int, entered: bool) {
            if entered { root.hovered-enemy = enemy; root.hovered-position = position; }
            else if root.hovered-enemy == enemy && root.hovered-position == position { root.hovered-position = -1; }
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
            root.analysis = false; root.settings-open = false;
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
                    root.scroll-request += 1;
                }
            } else if event.text == Key.Return {
                if !event.repeat && root.rows.length > 0 {
                    keys.focus();
                    if root.selected-row < 0 || root.selected-row >= root.rows.length { root.selected-row = 0; root.scroll-request += 1; }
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
            if analysis { root.category = -1; }
            else { root.opponent = root.selected-enemy; }
            keys.focus(); root.refresh();
        }
        function shortcut(event: KeyEvent) -> EventResult {
            if root.report-open || root.reading-open {
                if event.text == Key.Escape && !event.repeat { root.dismiss(); }
                else if !root.reading-open && event.text == " " && !event.repeat { root.toggle-report-lines(); }
                else if !root.reading-open && root.report-lines.length > 0 {
                    if event.text == Key.UpArrow || event.text == Key.DownArrow {
                        root.report-index = clamp(root.report-index + (event.text == Key.UpArrow ? -1 : 1), 0, root.report-lines.length - 1);
                    } else if !event.repeat && root.report-index >= 0 && root.report-index < root.report-lines.length {
                        let line = root.report-lines[root.report-index];
                        if event.text == Key.Return { root.decompose(line.reading); }
                        else if event.text == "f" { root.follow(line.relation == "vs" ? !root.report-enemy : root.report-enemy, line.second); }
                    }
                }
                return accept;
            }
            if event.modifiers.alt || event.modifiers.meta { return reject; }
            let enemy = root.card-menu ? root.menu-enemy : root.hovered-enemy;
            let position = root.hovered-position;
            let role = root.card-menu ? root.menu-role : position < 0 ? -1 : enemy ? root.enemy-order[position] : root.ally-order[position];
            if role >= 0 && (!root.card-menu || root.menu-filled) && !event.modifiers.control && !event.modifiers.shift && !event.repeat && (root.card-menu ||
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
                else if event.text == Key.DownArrow { root.menu-index = mod(root.menu-index + 1, root.menu-count); }
                else if event.text == Key.UpArrow { root.menu-index = mod(root.menu-index + root.menu-count - 1, root.menu-count); }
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
                if root.settings-open { root.close-settings(); return accept; }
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
            if !event.modifiers.shift && (event.text == "f" || event.text == "k") && !root.analysis && !root.settings-open {
                root.focus-search();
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
                    Label { text: "OXIDEDRAFT"; font-weight: 700; font-size: 48px; letter-spacing: 1px; width: 268px; }
                    VerticalLayout { width: 112px; padding-top: 23px;
                        Label { text: root.app-version; color: #858585; font-size: Theme.heading; }
                    }
                    VerticalLayout {
                        horizontal-stretch: 1; alignment: center; padding-right: 8px;
                        Label { text: root.patch.to-uppercase(); font-size: 14px; color: Theme.muted; horizontal-alignment: right; }
                        if root.updated != "" : Label { text: root.updated.to-uppercase(); font-size: 14px; color: Theme.muted; horizontal-alignment: right; }
                    }
                    VerticalLayout { alignment: center;
                        Rectangle {
                            width: root.connection == "Not connected" ? 156px : 168px; height: 34px; border-radius: 15px;
                            background: root.connected ? Theme.text : status-help.has-hover ? Theme.border : Theme.surface;
                            Label { x: 0px; width: parent.width - (status-help.enabled ? 17px : 0px);
                                text: root.connection.to-uppercase(); horizontal-alignment: center;
                                color: root.connected ? Theme.surface : Theme.text;
                                font-weight: 600; font-size: Theme.small; }
                            if status-help.enabled : Rectangle {
                                x: parent.width - 24px; width: 16px; height: 16px; border-radius: 8px; background: Theme.muted;
                                Label { text: "?"; color: Theme.primary; horizontal-alignment: center; font-size: 14px; font-weight: 700; }
                            }
                            status-help := TouchArea { enabled: root.connection == "Not connected"; mouse-cursor: help; }
                        }
                    }
                    gear := FlatAction {
                        width: 44px; accessible-label: "Settings"; active: root.settings-open;
                        press => { root.open-settings(); }
                        Path {
                            width: 30px; height: 30px; viewbox-width: 24; viewbox-height: 24;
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
            if root.update-status != "" && !root.update-blocked : Rectangle {
                height: 42px; background: Theme.surface;
                HorizontalLayout { padding: 4px; padding-left: 12px; spacing: 8px;
                    Label { horizontal-stretch: 1; text: root.update-status; font-size: Theme.small; }
                    if root.update-offered : SettingButton { width: 190px; active: true; caption: "Update and restart"; press => { root.install-update(); } }
                    SettingButton { width: 100px; caption: root.update-offered ? "Later" : root.update-working ? "Cancel" : "Dismiss"; press => { root.dismiss-update(); } }
                }
            }
            HorizontalLayout {
                spacing: 1px;
                Sidebar {
                    width: root.width / 6; heading: "ALLY"; rate: root.ally-rate; winrate: root.ally-winrate; accent: Theme.ally;
                    picks: root.allies; order: root.ally-order; mix: root.ally-mix; live: root.live;
                    lock-in-visible: root.lock-in-visible; lock-in-enabled: root.lock-in-enabled; lock-in-busy: root.lock-in-busy;
                                        selected: root.selected-enemy ? -1 : root.selected-position;
                    inspect(pick) => {root.inspect(false,pick,false);}
                    choose(i) => { root.select-side(false,i); } remove(i) => { root.remove(false,i); } stats(i) => {root.stats(false,i);}
                    lock_role(slot, target) => { root.lock_role(false, slot, target); }
                    options(role, position) => { root.open-card-menu(false, role, position); }
                    hover(position, entered) => { root.hover-card(false, position, entered); }
                    lock-in => { root.lock-in(); }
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
                            if root.ready : FlatAction { width: 140px; caption: "DRAFT ANALYSIS"; active: root.analysis;
                                press => { root.switch-view(true); } }
                            Label {
                                text: !root.ready || root.analysis ? "" : root.selected-row >= 0 ? (root.live ? "Enter: Preview" : "Enter: Pick · Ctrl+Enter: Preview") + " · Ctrl+D: Star" : root.hover-note != "" ? root.hover-note : root.rows.length + (root.rows.length == 1 ? " recommendation" : " recommendations");
                                font-size: root.hover-note == "" && root.selected-row < 0 ? Theme.small : 15px;
                                horizontal-stretch: 1; preferred-width: 0px; min-width: 0px; wrap: word-wrap;
                                color: Theme.muted; horizontal-alignment: right;
                            }
                            if !root.live : FlatAction { width: 90px; caption: "RESET DRAFT"; size: Theme.small; press => { root.reset(); } }
                        }
                    }
                    if root.save-error != "" : Label { text: root.save-error; color: #ff907d; height: 24px; }
                    if root.analysis : VerticalLayout {
                        spacing: 6px; vertical-stretch: 1;
                        if root.category >= 0 : HorizontalLayout {
                            height: 40px; spacing: 7px;
                            Label { text: "CURRENT DRAFT"; font-weight: 600; font-size: Theme.heading; }
                            for side[i] in ["ALLY", "OPPONENT"] : AnalysisTab {
                                width: 118px; caption: side; active: root.opponent == (i == 1); accent: i == 0 ? Theme.ally : Theme.opponent;
                                press => { if self.active { return; } root.opponent = i == 1; root.refresh(); }
                            }
                        }
                        // Give expanded role details the metric strip's space on short screens.
                        if root.category == 4 && (!root.scale-champions || root.height >= 750px) : HorizontalLayout {
                            height: 88px; spacing: 5px;
                            for metric[i] in root.metrics : Rectangle {
                                preferred-width: 0px; horizontal-stretch: 1;
                                background: i == 3 ? root.team-color.with-alpha(0.12) : Theme.primary;
                                VerticalLayout { alignment: center; spacing: 2px;
                                    Label { text: (i == 1 || i == 2 ? "TEAM " : "") + metric.title.to-uppercase(); horizontal-alignment: center; color: Theme.muted; font-size: Theme.normal; }
                                    Label { text: metric.rate == "" ? metric.value : metric.rate; horizontal-alignment: center; font-size: Theme.analysis-value; font-weight: 600;
                                        color: metric.rate == "" ? Theme.muted : Theme.rating(metric.winrate); }
                                }
                            }
                        }
                        HorizontalLayout { height: 46px;
                            AnalysisTab { caption: "SCALING"; active: root.category == 4; accent: root.team-color; press => { root.show-category(4); } }
                            AnalysisTab {
                                caption: "OVERVIEW";
                                active: root.category == -1; accent: Theme.secondary; press => {root.show-category(-1);}
                            }
                        }
                        if root.category == -1 : overview-scroll := ScrollView {
                            vertical-stretch: 1;
                            content-y <=> root.overview-scroll-y;
                            property <length> avail-width: root.width * 4 / 6 - 44px;
                            property <bool> pair-contributions: avail-width >= (root.ignore-winrates ? 1120px : 1280px);
                            property <bool> pair-champions: avail-width >= 740px;
                            property <bool> pair-duos: avail-width >= 1120px;
                            function jump-to(section: int) {
                                if section == 0 { root.expanded-contributions = true; }
                                else if section == 1 && !root.ignore-winrates { root.expanded-champions = true; }
                                else if section == 2 { root.expanded-matchups = true; }
                                else if section == 3 { root.expanded-duos = true; }
                                else { return; }
                                let target = section == 0 ? contributions-section.y
                                    : section == 1 ? champions-section.y
                                    : section == 2 ? matchups-section.y
                                    : duos-section.y;
                                let max-scroll = max(0px, overview-content.height - overview-scroll.visible-height);
                                root.overview-overflow = max-scroll;
                                root.overview-scroll-y = -clamp(target, 0px, max-scroll);
                            }
                            overview-content := VerticalLayout {
                                spacing: 10px;
                                padding-right: 4px;
                                Rectangle {
                                    height: 68px; border-radius: 6px; border-width: 2px;
                                    border-color: root.dodge-state == 2 ? Theme.opponent : root.dodge-state == 1 ? #d6a24f : root.dodge-state == 3 ? Theme.gain : Theme.border;
                                    background: root.dodge-state == 2 ? Theme.opponent.with-alpha(0.16) : root.dodge-state == 1 ? #d6a24f.with-alpha(0.12) : root.dodge-state == 3 ? Theme.gain.with-alpha(0.12) : Theme.primary;
                                    VerticalLayout { padding-left: 12px; padding-right: 12px; alignment: center; spacing: 1px;
                                        Label {
                                            text: root.dodge-title.to-uppercase();
                                            horizontal-alignment: center; font-size: 25px; font-weight: 700; font-italic: true;
                                            color: root.dodge-state == 2 ? Theme.loss : root.dodge-state == 1 ? #f0c26f : root.dodge-state == 3 ? Theme.gain : Theme.text;
                                        }
                                        if root.dodge-message != "" : Label {
                                            text: root.dodge-message;
                                            horizontal-alignment: center; font-family: Theme.body; font-size: 17px; color: Theme.text;
                                        }
                                    }
                                }
                                VerticalLayout {
                                    spacing: 5px;
                                    OverviewHeading {
                                        title: "INSIGHTS"; expanded <=> root.expanded-insights;
                                        has-more: root.insights-good.length > 3 || root.insights-bad.length > 3;
                                    }
                                    if root.insights-good.length == 0 && root.insights-bad.length == 0 : Rectangle {
                                        height: 36px; background: Theme.primary; border-radius: 5px;
                                        Label { x: 12px; width: parent.width - 24px; text: "No standout advantages or risks yet."; font-family: Theme.body; font-size: 14px; color: Theme.muted; }
                                    }
                                    if root.insights-good.length > 0 || root.insights-bad.length > 0 : HorizontalLayout {
                                        spacing: 8px;
                                        if root.insights-good.length > 0 : VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px; alignment: start;
                                            for i in (root.expanded-insights ? root.insights-good.length : min(3, root.insights-good.length)) : InsightCard { item: root.insights-good[i]; inspect(enemy, pick) => { root.inspect(enemy, pick, false); } }
                                        }
                                        if root.insights-bad.length > 0 : VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px; alignment: start;
                                            for i in (root.expanded-insights ? root.insights-bad.length : min(3, root.insights-bad.length)) : InsightCard { item: root.insights-bad[i]; inspect(enemy, pick) => { root.inspect(enemy, pick, false); } }
                                        }
                                    }
                                }
                                // Keep metric focus when sorting replaces the summary models.
                                HorizontalLayout { height: 96px; spacing: 6px;
                                    for i in 4 : OverviewMetricCard {
                                        wide: root.width >= 1380px;
                                        metric: root.ally-summary[i]; kind: i; team-label: "ALLY"; accent: Theme.ally;
                                        jump(section) => { overview-scroll.jump-to(section); }
                                    }
                                }
                                contributions-section := VerticalLayout {
                                    spacing: 6px;
                                    OverviewHeading {
                                        title: root.ignore-winrates ? "CONTRIBUTIONS · Base off" : "CONTRIBUTIONS";
                                        expanded <=> root.expanded-contributions;
                                        has-more: root.ally-contributions.length > 3 || root.enemy-contributions.length > 3;
                                    }
                                    if overview-scroll.pair-contributions : HorizontalLayout {
                                        spacing: 10px;
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "ALLY"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                            ContributionTable { expanded: root.expanded-contributions; inspect(pick) => {root.inspect(false,pick,false);} sort(c) => {root.sort-overview(0, c);} sort-column: root.overview-sort-col[0]; sort-descending: root.overview-sort-desc[0]; rows: root.ally-contributions; footer: root.ally-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.ally; }
                                        }
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "OPPONENT"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                            ContributionTable { expanded: root.expanded-contributions; inspect(pick) => {root.inspect(true,pick,false);} sort(c) => {root.sort-overview(1, c);} sort-column: root.overview-sort-col[1]; sort-descending: root.overview-sort-desc[1]; rows: root.enemy-contributions; footer: root.enemy-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.opponent; }
                                        }
                                    }
                                    if !overview-scroll.pair-contributions : VerticalLayout {
                                        spacing: 8px;
                                        Label { text: "ALLY"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                        ContributionTable { expanded: root.expanded-contributions; inspect(pick) => {root.inspect(false,pick,false);} sort(c) => {root.sort-overview(0, c);} sort-column: root.overview-sort-col[0]; sort-descending: root.overview-sort-desc[0]; rows: root.ally-contributions; footer: root.ally-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.ally; }
                                        Label { text: "OPPONENT"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                        ContributionTable { expanded: root.expanded-contributions; inspect(pick) => {root.inspect(true,pick,false);} sort(c) => {root.sort-overview(1, c);} sort-column: root.overview-sort-col[1]; sort-descending: root.overview-sort-desc[1]; rows: root.enemy-contributions; footer: root.enemy-contrib-footer; show-base: !root.ignore-winrates; accent: Theme.opponent; }
                                    }
                                }
                                champions-section := VerticalLayout {
                                    spacing: 6px;
                                    if !root.ignore-winrates : VerticalLayout {
                                        spacing: 6px;
                                        OverviewHeading {
                                            title: "CHAMPIONS · Adjusted base"; expanded <=> root.expanded-champions;
                                            has-more: root.ally-champions.length > 3 || root.enemy-champions.length > 3;
                                        }
                                        if overview-scroll.pair-champions : HorizontalLayout {
                                            spacing: 10px;
                                            VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                                Label { text: "ALLY"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                                ChampionTable { expanded: root.expanded-champions; rows: root.ally-champions; footer: root.ally-champ-footer; accent: Theme.ally; sort-column: root.overview-sort-col[2]; sort-descending: root.overview-sort-desc[2]; sort(c) => {root.sort-overview(2, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                            }
                                            VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                                Label { text: "OPPONENT"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                                ChampionTable { expanded: root.expanded-champions; rows: root.enemy-champions; footer: root.enemy-champ-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[3]; sort-descending: root.overview-sort-desc[3]; sort(c) => {root.sort-overview(3, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                            }
                                        }
                                        if !overview-scroll.pair-champions : VerticalLayout {
                                            spacing: 8px;
                                            Label { text: "ALLY"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                            ChampionTable { expanded: root.expanded-champions; rows: root.ally-champions; footer: root.ally-champ-footer; accent: Theme.ally; sort-column: root.overview-sort-col[2]; sort-descending: root.overview-sort-desc[2]; sort(c) => {root.sort-overview(2, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                            Label { text: "OPPONENT"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                            ChampionTable { expanded: root.expanded-champions; rows: root.enemy-champions; footer: root.enemy-champ-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[3]; sort-descending: root.overview-sort-desc[3]; sort(c) => {root.sort-overview(3, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                        }
                                    }
                                }
                                matchups-section := VerticalLayout {
                                    spacing: 4px;
                                    OverviewHeading {
                                        title: "MATCHUPS"; expanded <=> root.expanded-matchups;
                                        has-more: root.matchups.length > 3;
                                        for mode[i] in ["Head 2 Head", "All"] : SettingButton {
                                            size: Theme.normal; width: i == 0 ? 120px : 60px; caption: mode;
                                            active: root.head-to-head == (i == 0); accent: Theme.ally;
                                            press => {root.head-to-head = i == 0; root.refresh();}
                                        }
                                    }

                                    MatchupTable { expanded: root.expanded-matchups; rows: root.matchups; footer: root.matchup-footer; sort-column: root.overview-sort-col[4]; sort-descending: root.overview-sort-desc[4]; sort(c) => {root.sort-overview(4, c);} inspect(enemy,pick) => {root.inspect(enemy,pick,false);} decompose(r) => {root.decompose(r);} }
                                }
                                duos-section := VerticalLayout {
                                    spacing: 6px;
                                    OverviewHeading {
                                        title: "DUOS"; expanded <=> root.expanded-duos;
                                        has-more: root.ally-duos.length > 3 || root.enemy-duos.length > 3;
                                    }
                                    if overview-scroll.pair-duos : HorizontalLayout {
                                        spacing: 10px;
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "ALLY"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                            DuoTable { expanded: root.expanded-duos; rows: root.ally-duos; footer: root.ally-duo-footer; accent: Theme.ally; sort-column: root.overview-sort-col[5]; sort-descending: root.overview-sort-desc[5]; sort(c) => {root.sort-overview(5, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                        }
                                        VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 4px;
                                            Label { text: "OPPONENT"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                            DuoTable { expanded: root.expanded-duos; rows: root.enemy-duos; footer: root.enemy-duo-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[6]; sort-descending: root.overview-sort-desc[6]; sort(c) => {root.sort-overview(6, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                        }
                                    }
                                    if !overview-scroll.pair-duos : VerticalLayout {
                                        spacing: 8px;
                                        Label { text: "ALLY"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.ally; }
                                        DuoTable { expanded: root.expanded-duos; rows: root.ally-duos; footer: root.ally-duo-footer; accent: Theme.ally; sort-column: root.overview-sort-col[5]; sort-descending: root.overview-sort-desc[5]; sort(c) => {root.sort-overview(5, c);} inspect(pick) => {root.inspect(false,pick,false);} decompose(r) => {root.decompose(r);} }
                                        Label { text: "OPPONENT"; height: 28px; font-size: 20px; font-weight: 600; color: Theme.opponent; }
                                        DuoTable { expanded: root.expanded-duos; rows: root.enemy-duos; footer: root.enemy-duo-footer; accent: Theme.opponent; sort-column: root.overview-sort-col[6]; sort-descending: root.overview-sort-desc[6]; sort(c) => {root.sort-overview(6, c);} inspect(pick) => {root.inspect(true,pick,false);} decompose(r) => {root.decompose(r);} }
                                    }
                                }

                            }
                        }
                        if root.category == 4 : scale-scroll := ScrollView {
                            vertical-stretch: 1;
                            VerticalLayout {
                                ScalingChart {
                                    height: max(root.scale-champions ? 420px + 5 * Theme.scaling-row + 42px : 420px, scale-scroll.visible-height);
                                    bucket <=> root.scale-bucket; champions <=> root.scale-champions;
                                    reveal-champions(open) => {
                                        scale-scroll.content-y = open ? min(0px, scale-scroll.visible-height - self.height) : 0px;
                                    }
                                    takeaway: root.scale-takeaway;
                                    draft-context: "Actual draft";
                                    ally-curve: root.ally-curve; enemy-curve: root.enemy-curve; scale-span: root.scale-span;
                                }
                            }
                        }
                    }
                    if !root.analysis : VerticalLayout {
                        spacing: 0px; vertical-stretch: 1; padding-top: 10px;
                    HorizontalLayout {
                        spacing: root.width < 1140px ? 8px : 16px; height: 44px;
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.surface; border-radius: 6px;
                            border-width: 1px; border-color: root.draft-search-focused ? Theme.ally : transparent;
                            Path { x: 12px; width: 18px; height: 18px; viewbox-width: 24; viewbox-height: 24;
                                stroke: Theme.muted; stroke-width: 1.8px;
                                commands: "M17 10 A7 7 0 1 1 3 10 A7 7 0 1 1 17 10 M15 15 L22 22";
                            }
                            if root.query == "" : Label { x: 40px; text: "SEARCH"; font-size: 21px; color: Theme.muted; }
                            search := TextInput {
                                x: 40px; width: parent.width - 72px; height: parent.height;
                                enabled: !root.settings-open && !root.filters-open;
                                color: Theme.text; font-size: 21px; vertical-alignment: center; single-line: true;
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
                                    available: self.pick.key == "" || self.pick.local-hover || (self.pick.hovering && !root.analyze-hovers);
                                    RoleIcon { slot: i; width: 32px; height: 32px; opacity: parent.active || parent.hovered ? 1 : 0.75; }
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
                            press => {root.analyze-hovers = !root.analyze-hovers; root.save-settings();}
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
                                                                : root.pool-only && !root.opponent ? "No eligible favorites. Turn off Favorites only to star other champions."
                                                                : "No eligible picks. Try another role or team.";
                                                            wrap: word-wrap; horizontal-alignment: center;
                                                        }
                            if root.failed : Chip { caption: "Retry download"; press => {root.retry();} }
                        }
                        ListView {
                            property <int> scroll-tick: root.scroll-request;
                            property <int> center-tick: root.center-scroll-request;
                            changed scroll-tick => {
                                if root.selected-row >= 0 && root.selected-row < root.rows.length {
                                    self.ensure-row-visible(root.selected-row, ScrollBehavior.instant);
                                    root.draft-scroll-y = self.content-y;
                                }
                            }
                            changed center-tick => {
                                if root.selected-row >= 0 && root.selected-row < root.rows.length {
                                    let total = root.rows.length * 68px;
                                    let max-scroll = max(0px, total - self.visible-height);
                                    let target = root.selected-row * 68px + 34px - self.visible-height / 2;
                                    self.content-y = -clamp(target, 0px, max-scroll);
                                    root.draft-scroll-y = self.content-y;
                                    root.draft-viewport-height = self.visible-height;
                                }
                            }
                            changed content-y => { root.draft-scroll-y = self.content-y; }
                            changed visible-height => { root.draft-viewport-height = self.visible-height; }
                            visible: root.rows.length > 0;
                            for row[i] in root.rows : Rectangle {
                                property <bool> selected: root.selected-row == i;
                                property <bool> hovered: hit.has-hover || star.has-hover;
                                property <color> accent: root.opponent ? Theme.opponent : Theme.ally;
                                opacity: row.unavailable || row.banned ? 0.55 : 1;
                                height: 68px; background: selected ? accent.with-alpha(0.2) : hovered ? Theme.surface : Theme.primary;
                                Rectangle { height: 1px; y: parent.height - 1px; background: Theme.surface; }
                                animate background { duration: Theme.feedback; easing: ease-out; }
                                if selected : Rectangle { x: 0px; width: 3px; background: parent.accent; }
                                DraftColumns { x: 0px; width: headings.width; entry: row;
                                    reveal: parent.selected || parent.hovered; star-hover: star.has-hover;
                                    show-advanced: root.show-advanced-winrates;
                                    sort-column: root.sort-column; sort-descending: root.sort-descending;
                                }
                                star := TouchArea { x: 0px; width: 37px; mouse-cursor: pointer; clicked => {root.favorite(row.key,row.slot);} }
                                hit := TouchArea { x: star.width; width: headings.width - self.x; mouse-cursor: pointer;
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
                                    pointer-event(event) => {
                                        if event.button == PointerEventButton.right && event.kind == PointerEventKind.down {
                                            root.show-preview(row);
                                        }
                                    }
                                    clicked => {
                                        if root.live {
                                            if root.can-hover && !root.opponent && !row.banned && !row.unavailable {
                                                root.hover-live(row.key, row.slot);
                                            } else {
                                                root.show-preview(row);
                                            }
                                        } else {
                                            root.assign(row.key,row.slot);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if root.ready && root.notice != "" : Label { height: 26px; color: Theme.muted; font-size: 15px; text: root.notice; }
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
                    hover(position, entered) => { root.hover-card(true, position, entered); }
                }
            }
        }
        if root.hint-index >= 0 && root.hint-index < root.rows.length && root.hints.length > 0 && !root.analysis && !root.settings-open && !root.card-menu && !root.filters-open && !root.report-open && !root.reading-open && !root.options-open && !root.shortcuts-open && !root.faq-open : Rectangle {
            width: 462px; height: self.preferred-height;
            x: root.hint-x + self.width + 22px < root.width ? root.hint-x + 14px : root.hint-x - self.width - 14px;
            y: clamp(root.hint-y - 20px, 6px, root.height - self.height - 6px);
            background: #141414fa; border-radius: 8px; border-width: 1px; border-color: Theme.border;
            VerticalLayout { padding: 12px; spacing: 6px;
                Label { height: 26px; text: root.rows[root.hint-index].pick.name.to-uppercase() + " · " + root.rows[root.hint-index].pick.role; font-weight: 700; }
                for hint in root.hints : hint-row := Rectangle {
                    height: hint.pairs.length == 0 ? 28px : 64px;
                    property <color> tint: hint.direction > 0 ? Theme.gain : hint.direction < 0 ? Theme.loss : Theme.muted;
                    Rectangle { x: 0px; width: 3px; border-radius: 2px; background: hint-row.tint; }
                    VerticalLayout { padding-left: 10px; alignment: center; spacing: 4px;
                        Label {
                            height: 24px;
                            text: (hint.pairs.length == 0 && hint.message != ""
                                ? hint.title + " (" + hint.message + ")"
                                : hint.title).to-uppercase();
                            font-size: 17px; font-weight: 700; font-italic: true; color: hint-row.tint;
                        }
                        if hint.pairs.length > 0 : Rectangle {
                            height: 36px;
                            for pair[index] in hint.pairs : HorizontalLayout {
                                x: index * 142px; width: 138px; height: 36px; spacing: 5px;
                                if pair.icon.w > 0 : Avatar { width: 32px; height: 32px; icon: pair.icon; }
                                VerticalLayout {
                                    Label { text: pair.name; font-family: Theme.body; font-size: 14px; }
                                    Label { text: pair.effect; font-size: 15px; font-weight: 600; color: hint-row.tint; }
                                }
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
                // Position explicitly so an empty report layout cannot constrain the window size.
                property <int> insight-rows: max(root.report.insights-good.length, root.report.insights-bad.length);
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                width: min(760px, root.width - 48px);
                height: min(root.height - 40px, 180px + (root.trial-pick.key != "" ? 32px : 0px)
                    + (root.report.insights.length > 0 ? 44px + self.insight-rows * 84px : 0px)
                    + (root.report-lines.length > 0 ? 44px + root.report-lines.length * 56px : 0px));
                background: Theme.panel; border-color: Theme.border; border-width: 1px; border-radius: 10px;
                TouchArea {}
                VerticalLayout { padding: 18px; spacing: 10px;
                    HorizontalLayout { height: 50px; spacing: 12px;
                        Identity { horizontal-stretch: 1; pick: root.report-pick; }
                        Label { text: root.report-enemy ? "OPPONENT" : "ALLY"; font-weight: 700; color: root.report-enemy ? Theme.opponent : Theme.ally; }
                        if root.ignore-winrates : Label { text: "Base off"; color: Theme.muted; font-size: Theme.small; }
                        if root.report.build != "" : Chip { height: 40px; width: 120px; caption: root.provider; press => {root.open-link(root.report.build);} }
                        Chip { height: 40px; width: 98px; caption: "Close · Esc"; press => { root.close-reports(); } }
                    }
                    if root.trial-pick.key != "" : Label { height: 22px; text: root.trial-pick.key == root.report-pick.key ? "PREVIEW" : "PREVIEW  ·  " + root.trial-pick.name + " · " + root.trial-pick.role; font-size: Theme.small; color: Theme.secondary; }
                    HorizontalLayout { height: 74px; spacing: 8px;
                        for m[i] in root.report.metrics : SummaryCard {
                            metric: m; accent: root.report-enemy ? Theme.opponent : Theme.ally;
                            if i == 0 && root.report.base.title != "" : TouchArea { mouse-cursor: pointer; clicked => { root.decompose(root.report.base); } }
                        }
                    }
                    if root.report.insights.length > 0 : VerticalLayout { spacing: 6px;
                        Label { text: "INSIGHTS"; font-size: 20px; font-weight: 700; color: Theme.text; }
                        HorizontalLayout { spacing: 14px;
                            if root.report.insights-good.length > 0 : VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 8px; alignment: start;
                                for hint in root.report.insights-good : ReportHintGroup {
                                    hint: hint;
                                    pick-selected(rel, p) => { root.follow(rel == "vs" ? !root.report-enemy : root.report-enemy, p); }
                                }
                            }
                            if root.report.insights-bad.length > 0 : VerticalLayout { horizontal-stretch: 1; preferred-width: 0px; spacing: 8px; alignment: start;
                                for hint in root.report.insights-bad : ReportHintGroup {
                                    hint: hint;
                                    pick-selected(rel, p) => { root.follow(rel == "vs" ? !root.report-enemy : root.report-enemy, p); }
                                }
                            }
                        }
                    }
                    if root.report-lines.length > 0 : HorizontalLayout { height: 34px; spacing: 12px;
                        Label { horizontal-stretch: 1; text: root.report-lines.length < root.report.lines.length ? "KEY PAIRS" : "PAIRS"; color: Theme.secondary; font-weight: 600; }
                        if root.report.highlights.length > 0 : Chip {
                            width: 146px; caption: (root.report-expanded ? "Show less" : "Show all (" + root.report.lines.length + ")") + " · Space";
                            press => { root.toggle-report-lines(); }
                        }
                        Label { width: 94px; text: "ADJUSTED"; color: Theme.muted; horizontal-alignment: right; font-size: Theme.small; }
                        Label { width: 104px; text: "IMPACT"; color: Theme.muted; horizontal-alignment: right; font-size: Theme.small; }
                        Rectangle { width: 14px; }
                    }
                    if root.report-lines.length > 0 : ListView {
                        vertical-stretch: 1;
                        property <int> selection: root.report-index;
                        changed selection => { if self.selection >= 0 { self.ensure-row-visible(self.selection, ScrollBehavior.instant); } }
                        for line[i] in root.report-lines : Rectangle {
                            height: 56px; background: root.report-index == i || link.has-hover || rate.has-hover ? Theme.surface : Theme.primary;
                            Rectangle { y: parent.height - 2px; height: 2px; background: Theme.panel; }
                            HorizontalLayout { padding-left: 12px; padding-right: 12px; spacing: 12px;
                                Label { width: 42px; text: line.relation == "vs" ? "VS" : "WITH"; font-size: Theme.small; color: Theme.muted; }
                                Rectangle { horizontal-stretch: 1;
                                    Identity { pick: line.second; }
                                    link := TouchArea { mouse-cursor: pointer; clicked => { root.follow(line.relation == "vs" ? !root.report-enemy : root.report-enemy, line.second); } }
                                }
                                Rectangle { width: 210px;
                                    HorizontalLayout { spacing: 12px;
                                        Label { width: 94px; text: line.reading.adjusted; font-size: Theme.heading; color: line.reading.has_observed ? Theme.text : Theme.muted; horizontal-alignment: right; }
                                        Label { width: 104px; text: line.reading.has_observed ? line.impact.value : "—"; font-size: Theme.heading; font-weight: 600; color: !line.reading.has_observed ? Theme.muted : line.impact.direction > 0 ? Theme.gain : line.impact.direction < 0 ? Theme.loss : Theme.text; horizontal-alignment: right; }
                                    }
                                    rate := TouchArea { mouse-cursor: pointer; clicked => { root.decompose(line.reading); } }
                                }
                            }
                        }
                    }
                }
            }
        }
        if root.reading-open : Rectangle {
            background: #000000bb;
            TouchArea { clicked => { root.dismiss(); } }
            Rectangle {
                width: min(720px, root.width - 48px); height: 300px; background: Theme.panel; border-radius: 10px; border-color: Theme.border; border-width: 1px;
                TouchArea {}
                VerticalLayout { padding: 20px; spacing: 10px;
                    HorizontalLayout { height: 32px; spacing: 8px;
                        Label { horizontal-stretch: 1; text: "WINRATE DECOMPOSITION"; font-size: 22px; font-weight: 700; }
                        Chip { width: 98px; caption: "Close · Esc"; press => {root.dismiss();} }
                    }
                    HorizontalLayout { height: 26px; spacing: 8px;
                        Label { text: root.reading.title; color: Theme.secondary; font-weight: 600; }
                        if root.reading.kind != "" : Label { text: "·  " + root.reading.kind; font-family: Theme.body; font-size: 15px; color: Theme.muted; }
                        if root.reading.risk_label != "" : Label { horizontal-stretch: 1; text: root.reading.risk_label; font-family: Theme.body; font-size: 15px; color: Theme.muted; horizontal-alignment: right; }
                    }
                    HorizontalLayout { height: 96px; spacing: 8px;
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.primary; border-radius: 5px;
                            VerticalLayout { alignment: center; spacing: 2px; padding: 6px;
                                Label { text: "ADJUSTED (MODEL)"; horizontal-alignment: center; font-size: 15px; color: Theme.muted; }
                                Label { text: root.reading.has_observed ? root.reading.adjusted : "—"; font-size: 28px; font-weight: 700; horizontal-alignment: center; color: root.reading.has_observed ? Theme.rating(root.reading.adjusted_wr) : Theme.muted; }
                                Label { text: "Risk-weighted"; horizontal-alignment: center; font-family: Theme.body; font-size: 14px; color: Theme.muted; }
                            }
                        }
                        Rectangle {
                            horizontal-stretch: 1; background: Theme.primary; border-radius: 5px;
                            VerticalLayout { alignment: center; spacing: 2px; padding: 6px;
                                Label { text: "OBSERVED SAMPLE"; horizontal-alignment: center; font-size: 15px; color: Theme.muted; }
                                Label { text: root.reading.observed; font-size: 28px; font-weight: 700; horizontal-alignment: center; color: root.reading.has_observed ? Theme.rating(root.reading.observed_wr) : Theme.muted; }
                                Label { text: "Without risk prior"; horizontal-alignment: center; font-family: Theme.body; font-size: 14px; color: Theme.muted; }
                            }
                        }
                    }
                    Label {
                        text: root.reading.explanation != "" ? root.reading.explanation : "The model shrinks small samples toward the baseline according to your risk setting. Observed pair rates normalize out individual champion winrates.";
                        font-family: Theme.body; color: Theme.muted; font-size: 15px; wrap: word-wrap;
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
                width: 760px; height: min(root.height - 16px, 760px);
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
                            HorizontalLayout { height: 38px;
                                Label { text: "Ignore individual champion winrates"; horizontal-stretch: 1; }
                                Switch { checked <=> root.ignore-winrates; toggled => { root.save-settings(); } }
                            }
                            HorizontalLayout { height: 38px; spacing: 6px;
                                Label { text: "Risk level"; width: 180px; }
                                for level[i] in ["Very low", "Low", "Medium", "High", "Very high"] : SettingButton {
                                    caption: level; active: root.risk == i; press => {root.risk = i; root.save-settings();}
                                }
                            }
                            Label { height: 22px; font-size: 15px; color: Theme.muted; text: "Lower risk gives less weight to results from small samples."; }
                            Label { text: "UI"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 38px;
                                Label { text: "Place favorites at top of suggestions"; horizontal-stretch: 1; }
                                Switch { checked <=> root.favorites-first; toggled => { root.save-settings(); } }
                            }
                            HorizontalLayout { height: 38px; spacing: 6px;
                                Label { text: "Place banned champion suggestions at"; width: 296px; }
                                for mode[i] in ["Bottom", "In place", "Hidden"] : SettingButton {
                                    caption: mode; active: root.ban-placement == i; press => {root.ban-placement = i; root.save-settings();}
                                }
                            }
                            HorizontalLayout { height: 38px; spacing: 6px;
                                Label { text: "Place unowned champion suggestions at"; width: 296px; }
                                for mode[i] in ["Bottom", "In place", "Hidden"] : SettingButton {
                                    caption: mode; active: root.unavailable-mode == i; press => {root.unavailable-mode = i; root.save-settings();}
                                }
                            }
                            HorizontalLayout { height: 38px;
                                Label { text: "Show advanced winrates"; horizontal-stretch: 1; }
                                Switch { checked <=> root.show-advanced-winrates; toggled => { root.save-settings(); } }
                            }
                            Label { text: "LEAGUE CLIENT"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 38px;
                                Label { text: "Disable League client integration"; horizontal-stretch: 1; }
                                Switch { checked <=> root.disable-lcu; toggled => { root.save-settings(); } }
                            }
                            HorizontalLayout { height: 38px; spacing: 6px;
                                Label { text: "Import favorites from League client"; horizontal-stretch: 1; }
                                if root.import-count > 0 : SettingButton { caption: "Import " + root.import-count; press => {root.import-favorites();} }
                                if root.import-count == 0 : Label {
                                    text: root.disable-lcu ? "Integration disabled" : !root.live ? "Available in champ select" : root.imported-count > 0 ? "Imported " + root.imported-count : "No new favorites";
                                    color: Theme.muted; font-size: Theme.small;
                                }
                            }
                            Label { text: "MISC"; font-size: 22px; font-weight: 600; }
                            HorizontalLayout { height: 38px; spacing: 6px;
                                Label { text: "Favorite builds site"; width: 180px; }
                                for site[i] in root.sites : SettingButton {
                                    caption: site; active: root.site-index == i; press => {root.site-index = i; root.save-settings();}
                                }
                            }
                            HorizontalLayout { height: 38px; spacing: 6px;
                                Label { text: "Minimum games per week"; width: 180px; }
                                for count in root.game-counts : SettingButton {
                                    caption: count; active: root.min-games == count; press => {root.choose-games(count);}
                                }
                            }
                            HorizontalLayout { height: 38px;
                                Label { text: "Analyze hovers"; horizontal-stretch: 1; }
                                Switch { checked <=> root.analyze-hovers; toggled => { root.save-settings(); } }
                            }
                            if root.windows-desktop : VerticalLayout {
                                spacing: 8px;
                                Label { text: "WINDOWS"; font-size: 22px; font-weight: 600; }
                                HorizontalLayout { height: 38px;
                                    Label { text: "Minimize in game"; horizontal-stretch: 1; }
                                    Switch { checked <=> root.auto-minimize; toggled => { root.save-settings(); } }
                                }
                                HorizontalLayout { height: 38px;
                                    Label { text: "Open when it’s your turn to pick"; horizontal-stretch: 1; }
                                    Switch { checked <=> root.auto-open-on-turn; toggled => { root.save-settings(); } }
                                }
                                HorizontalLayout { height: 38px;
                                    Label { text: "Start with Windows"; horizontal-stretch: 1; }
                                    Switch { checked <=> root.startup-enabled; enabled: !root.startup-busy; toggled => { if !root.startup-busy { root.set-startup(self.checked); } } }
                                }
                                if root.startup-error != "" : Label { text: root.startup-error; color: #ff907d; height: 20px; }
                            }
                        }
                    }
                }
            }
        }
        }
        if root.options-open : Rectangle {
            TouchArea { clicked => { root.options-open = false; } }
            Rectangle {
                x: parent.width - self.width - 8px; y: 56px; width: 248px; height: root.windows-desktop ? 416px : 376px;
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
                    FlatAction { caption: "LeagueOfItems";
                        background: self.hovered || root.menu-index == root.sites.length + 1 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 1); } }
                    FlatAction { caption: "Keyboard shortcuts · F1";
                        background: self.hovered || root.menu-index == root.sites.length + 2 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 2); } }
                    if root.windows-desktop : FlatAction { caption: "Check for updates";
                        background: self.hovered || root.menu-index == root.sites.length + 3 ? Theme.surface : transparent;
                        press => { root.choose-option(root.sites.length + 3); } }
                }
            }
        }
        if root.shortcuts-open : Rectangle {
            background: #00000099;
            TouchArea { clicked => { root.shortcuts-open = false; } }
            Rectangle {
                width: 540px; height: min(root.height - 40px, shortcuts-body.preferred-height);
                background: Theme.primary; border-radius: 10px;
                border-width: 1px; border-color: Theme.border;
                TouchArea {}
                shortcuts-body := VerticalLayout {
                    padding: 22px; spacing: 8px;
                    HorizontalLayout {
                        Label { text: "KEYBOARD SHORTCUTS"; font-size: Theme.heading; font-weight: 700; }
                        Chip { caption: "Close · Esc"; width: 94px; press => {root.shortcuts-open = false;} }
                    }
                    for item in [
                        {key: "Ctrl+, / F10", action: "Settings / Options menu"},
                        {key: "Ctrl+F / Ctrl+K", action: "Search champions"},
                        {key: "Ctrl+1–5 / Ctrl+0", action: "Top through Support / All roles"},
                        {key: "← →  /  H L", action: "Ally / Opponent outside search"},
                        {key: "↑ ↓  /  K J", action: "Highlight a recommendation"},
                        {key: "Enter", action: "Highlight first, then pick or preview live"},
                        {key: "Ctrl+Enter", action: "Preview (or right-click a row)"},
                        {key: "B / F on card", action: "Build / champion report"},
                        {key: "R / Del / Backspace", action: "Remove hovered manual pick"},
                        {key: "Ctrl+D", action: "Toggle highlighted favorite"},
                        {key: "Ctrl+Shift+R", action: "Reset manual draft"},
                        {key: "Esc", action: "Clear search or go back"}
                    ] : HorizontalLayout {
                        spacing: 12px;
                        Label { width: 152px; color: Theme.ally; font-weight: 600; text: item.key; }
                        Label { text: item.action; }
                    }
                }
            }
        }
        if root.faq-open : Rectangle {
            background: #00000099;
            TouchArea { clicked => { root.faq-open = false; } }
            Rectangle {
                width: 720px; height: min(root.height - 40px, 620px);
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
                            Label { text: "WHAT IS OXIDEDRAFT?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "OxideDraft is a tool to help you pick the best champion for each situation, based on the open-source DraftGap project by Vigo Vlugt. In the table, you can see all possible champions to pick, and their winrates when picked in this teamcomp."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "HOW DOES THIS WORK?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "OxideDraft analyzes base champion winrates, duos within each team, and every matchup between the two teams. It calculates the winrate of each team comp after picking a possible champion and shows this in the table."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "DOES OXIDEDRAFT HAVE ANY SHORTCOMINGS?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "OxideDraft is not perfect. Team comp identity (engage, poke) and damage composition are not used in the calculation, though damage shares are shown above each team winrate. The tool relies on data rather than opinions."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "WHERE IS THE DATA FROM?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "The data are current Plat+ Lolalytics solo/duo winrates from all regions of the last 30 days. The data is updated every 24 hours."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "HOW DOES THE RISK LEVEL WORK?"; font-weight: 700; color: Theme.secondary; }
                            Label { text: "The risk level controls how much to trust small sample sizes. Higher risk recommends duos and matchups with small samples, which can be inaccurate but may reveal strong niche options."; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; }
                            Label { text: "Questions, feedback, bug reports or feature requests: https://github.com/HuyTheSkeleton/oxidedraft/issues"; font-family: Theme.body; font-size: Theme.small; wrap: word-wrap; color: Theme.muted; }
                        }
                    }
                }
            }
        }
    }
}
