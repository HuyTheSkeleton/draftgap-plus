slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, ListView, Palette, ScrollView } from "std-widgets.slint";
    import "../../apps/frontend/public/fonts/Oswald-VariableFont_wght.ttf";
    import "../../apps/frontend/public/fonts/OpenSans-VariableFont_wdth,wght.ttf";

    global Theme {
        out property <string> display: "Oswald";
        out property <string> body: "Open Sans";
        out property <length> normal: 16px;
        out property <length> small: 14px;
        out property <length> heading: 18px;
        out property <duration> feedback: 150ms;
        out property <duration> count-up: 320ms;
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
    export struct Pick { slot: int, key: string, name: string, role: string, icon: Portrait, art: image, hovering: bool, pinned: bool }
    export struct Insight { title: string, message: string, direction: int }
    export struct PairMark { name: string, icon: Portrait, effect: string, exact: string, direction: int }
    export struct ScalePoint { valid: bool, fraction: float, label: string }
    export struct Row { key: string, slot: int, pick: Pick, tier: string, games: string, delta: string, rate: string, winrate: float, positive: bool, favorite: bool, unavailable: bool, banned: bool, champions: string, champions_wr: float, matchups: string, matchups_wr: float, duos: string, duos_wr: float, duo: PairMark, matchup: PairMark }
    export struct PoolEntry { key: string, name: string, icon: Portrait, favorite: bool }

    export struct DamageMix { physical: float, magic: float, legend: string }
    export struct Metric { rate: string, winrate: float, title: string, value: string, direction: int }
    export struct Detail { first: Pick, second: Pick, relation: string, games: string, impact: Metric }
    component Label inherits Text {
        color: Theme.text; font-size: Theme.normal; vertical-alignment: center;
        overflow: elide;
    }
    component Chip inherits Rectangle {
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
        hit := TouchArea { mouse-cursor: pointer; clicked => { root.press(); } }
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
                x: 0px; y: 0px; width: root.width; height: root.height;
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
    // Same 31×31 artwork as the frontend role components.
    component RoleIcon inherits Image {
        in property <int> slot;
        source: slot == 0 ? @image-url("../roles/top.svg") : slot == 1 ? @image-url("../roles/jungle.svg")
            : slot == 2 ? @image-url("../roles/mid.svg") : slot == 3 ? @image-url("../roles/bottom.svg")
            : @image-url("../roles/support.svg");
        image-fit: contain;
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
    component DraftColumns inherits HorizontalLayout {
        in property <bool> header;
        in property <Row> entry;
        in property <bool> reveal;
        in property <bool> star-hover;
        in property <bool> show-games;
        in property <bool> show-delta;
        in property <bool> show-advanced: false;
        spacing: 6px;
        Label { width: 34px; horizontal-alignment: center; font-size: 20px;
            text: root.header ? "" : root.entry.favorite ? "★" : "☆";
            opacity: root.entry.favorite || root.reveal ? 1 : 0;
            color: root.entry.favorite || root.star-hover ? Theme.gold : Theme.muted;
            animate opacity, color { duration: Theme.feedback; easing: ease-out; }
        }
        Label { width: 32px; horizontal-alignment: center; text: root.header ? "TIER" : root.entry.tier;
            font-size: root.header ? Theme.small : Theme.heading; font-weight: root.header ? 500 : 800;
            color: root.header ? Theme.muted : root.entry.tier == "S+" ? #ca82ff : root.entry.tier == "S" ? #ff6363 : root.entry.tier == "A" ? #ff994d : root.entry.tier == "B" ? #f5cd4c : root.entry.tier == "C" ? #55d68a : #9797a1;
        }
        Rectangle { width: 36px;
            if root.header : Label { text: "ROLE"; horizontal-alignment: center; font-size: Theme.small; color: Theme.muted; }
            if !root.header : RoleIcon { slot: root.entry.slot; width: 32px; height: 32px; accessible-label: root.entry.pick.role; }
        }
        Rectangle { horizontal-stretch: 1;
            if !root.header : Avatar { x: 0px; width: 36px; height: 36px; icon: root.entry.pick.icon; }
            Label { x: root.header ? 0px : 44px; width: parent.width - self.x;
                text: root.header ? "CHAMPION" : root.entry.pick.name.to-uppercase();
                font-size: root.header ? Theme.small : Theme.heading; color: root.header ? Theme.muted : Theme.text;
            }
        }
        if root.show-advanced : Label { width: 70px; text: root.header ? "CHAMPIONS" : root.entry.champions; horizontal-alignment: right; font-size: root.header ? Theme.small : Theme.normal; color: root.header ? Theme.muted : Theme.rating(root.entry.champions_wr); }
        if root.show-advanced : Label { width: 70px; text: root.header ? "MATCHUPS" : root.entry.matchups; horizontal-alignment: right; font-size: root.header ? Theme.small : Theme.normal; color: root.header ? Theme.muted : Theme.rating(root.entry.matchups_wr); }
        if root.show-advanced : Label { width: 70px; text: root.header ? "DUOS" : root.entry.duos; horizontal-alignment: right; font-size: root.header ? Theme.small : Theme.normal; color: root.header ? Theme.muted : Theme.rating(root.entry.duos_wr); }
        if !root.show-advanced && root.header : Label { width: 76px; text: "VS"; horizontal-alignment: right; font-size: Theme.small; color: Theme.muted; }
        if !root.show-advanced && !root.header : PairCell { mark: root.entry.matchup; }
        if !root.show-advanced && root.header : Label { width: 76px; text: "WITH"; horizontal-alignment: right; font-size: Theme.small; color: Theme.muted; }
        if !root.show-advanced && !root.header : PairCell { mark: root.entry.duo; }
        if root.show-games : Label { width: 78px; text: root.header ? "GAMES" : root.entry.games; horizontal-alignment: right; color: Theme.muted; font-size: root.header ? Theme.small : Theme.normal; }
        if root.show-delta : Label { width: 70px; text: root.header ? "DELTA" : root.entry.delta; horizontal-alignment: right; color: root.header ? Theme.muted : root.entry.positive ? Theme.gain : Theme.loss; font-size: root.header ? Theme.small : Theme.normal; }
        Label { width: 68px; text: root.header ? "WINRATE" : root.entry.rate; horizontal-alignment: right; color: root.header ? Theme.muted : Theme.rating(root.entry.winrate); font-size: root.header ? Theme.small : Theme.heading; }
        Rectangle { width: 60px; }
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
        property <bool> filled: pick.key != "";
        property <bool> show-actions: root.filled && (area.has-hover || build.hovered || remove-button.hovered);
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
            x: 8px; y: 4px; height: 34px; width: parent.width - (root.show-actions && !root.live ? 42px : 16px);
            text: root.filled ? root.pick.name.to-uppercase() : "PICK " + (root.slot + 1);
            font-size: parent.width < 190px ? 21px : 24px;
        }
        if root.filled || root.selected || area.has-hover : RoleIcon {
            slot: root.slot; width: 38px; height: 38px; x: parent.width - self.width - 5px; y: parent.height - self.height - 2px;
        }
        if root.pick.hovering || root.pick.pinned || area.has-hover || root.show-actions || root.selected : Label {
            x: 5px; y: parent.height - 32px; height: 22px; width: parent.width - 48px;
            horizontal-alignment: right; font-size: Theme.small;
            text: root.pick.hovering ? "HOVER" : root.pick.pinned ? "SET" : root.pick.role.to-uppercase();
            color: root.pick.hovering ? Theme.gold : Theme.text;
        }
        area := TouchArea {
            mouse-cursor: pointer;
            clicked => { if root.filled && !root.pick.hovering { root.inspect(); } else { root.choose(); } }
        }
        build := FlatAction {
            visible: root.filled; opacity: root.show-actions ? 1 : 0;
            animate opacity { duration: Theme.feedback; easing: ease-out; }
            x: 6px; y: parent.height - 34px; width: 64px; height: 30px;
            caption: "Build ↗"; size: Theme.small; active: true;
            background: #141414e6; border-radius: 4px; press => { root.stats(); }
        }
        remove-button := FlatAction {
            visible: root.filled && !root.live; opacity: root.show-actions ? 1 : 0;
            animate opacity { duration: Theme.feedback; easing: ease-out; }
            x: parent.width - 34px; y: 5px; width: 30px; height: 30px;
            caption: "×"; accessible-label: "Remove " + root.pick.name; size: 22px; active: true;
            background: #141414e6; border-radius: 4px; press => { root.remove(); }
        }
    }
    component Sidebar inherits Rectangle {
        in property <DamageMix> mix;
        in property <[Pick]> picks;
        in property <string> heading;
        in property <string> rate;
        in property <float> winrate;
        property <float> displayed: root.winrate;
        animate displayed { duration: Theme.count-up; easing: ease-out; }
        pure function intermediate-rate(value: float) -> string {
            let hundredths = round(value * 10000);
            return floor(hundredths / 100) + "." + (mod(hundredths, 100) < 10 ? "0" : "") + mod(hundredths, 100) + "%";
        }
        in property <color> accent;
        in property <int> selected;
        in property <bool> live;
        callback choose(int);
        callback inspect(string);
        callback remove(int);
        callback stats(int);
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
                    animate color { duration: Theme.count-up; easing: ease-out; }
                }
                if root.mix.legend != "" : Label { text: root.mix.legend; font-size: 11px; height: 18px; color: #cccdd5; horizontal-alignment: center; }
            }
            for p[i] in root.picks : ChampionCard {
                pick: p; slot: i; live: root.live; selected: root.selected == i; accent: root.accent;
                choose => { root.choose(i); } inspect => { root.inspect(p.key); }
                remove => { root.remove(i); } stats => { root.stats(i); }
            }
        }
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
        in property <string> app-version;
        in property <string> updated;
        in property <bool> connected;
        changed analysis => { keys.focus(); }
        property <int> pool-search-request;
        property <bool> restore-search;
        property <bool> draft-search-focused;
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
        in property <[ScalePoint]> ally-curve;
        in property <[ScalePoint]> enemy-curve;
        in property <int> scale-span: 5;
        in property <DamageMix> ally-mix;
        in property <DamageMix> enemy-mix;
        in property <[Metric]> metrics;
        in property <[Detail]> details;
        in property <[Insight]> insights;
        in-out property <bool> analyze-hovers: false;
        in-out property <bool> auto-minimize;
        in-out property <bool> disable-lcu;
        in property <bool> game-minimized;
        in property <bool> windows-desktop;
        in property <bool> startup-enabled;
        in property <bool> startup-busy;
        in property <string> startup-error;
        callback toggle-startup();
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
        function inspect-pick(enemy: bool, key: string) {
            if !root.ready { return; }
            root.settings-open = false; root.analysis = true; root.opponent = enemy;
            root.filter = -1; root.query = ""; root.preview-key = ""; root.focus-key = key;
            root.category = 5; root.refresh();
        }
        in-out property <string> preview-key;
        in-out property <int> preview-slot: -1;
        in-out property <int> category: 0;
        in-out property <bool> head-to-head: true;
        property <color> team-color: root.opponent ? Theme.opponent : Theme.ally;
        function show-category(index: int) { root.category = index; root.refresh(); }
        function show-preview(row: Row) {
            root.focus-key = ""; root.preview-key = row.key; root.preview-slot = row.slot;
            root.analysis = true; root.category = 5; root.refresh();
        }
        in property <[Pick]> allies;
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
        in-out property <string> query;
        out property <string> provider: root.sites[root.site-index];
        callback received();
        callback retry();
        callback refresh();
        callback assign(string,int);
        callback remove(bool,int);
        callback reset();
        callback stats(bool,int);
        function select-side(enemy: bool, slot: int) {
            root.focus-key = ""; root.preview-key = ""; root.analysis = false; root.settings-open = false;
            root.opponent = enemy; root.filter = slot; root.query = ""; root.refresh();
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
            root.focus-key = ""; root.preview-key = ""; keys.focus(); root.refresh();
        }
        function shortcut(event: KeyEvent) -> EventResult {
            if event.modifiers.alt || event.modifiers.meta { return reject; }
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
                else if root.analysis { root.analysis = false; root.focus-key = ""; root.preview-key = ""; }
                else if root.query != "" { root.query = ""; }
                else if root.selected-row >= 0 { root.selected-row = -1; }
                else { root.filter = -1; }
                root.refresh();
                return accept;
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
                    Label { text: "DRAFTGAP+"; font-weight: 600; font-size: 46px; letter-spacing: 1px; width: 226px; }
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
                            width: 156px; height: 30px; border-radius: 15px;
                            background: root.connected ? Theme.text : Theme.surface;
                            Label { text: root.connection.to-uppercase(); horizontal-alignment: center;
                                color: root.connected ? Theme.surface : Theme.text;
                                font-weight: root.connected ? 700 : 400; font-size: Theme.small; }
                        }
                    }
                    if root.live : VerticalLayout { alignment: center; Chip {
                        width: 154px; active: root.analyze-hovers; accent: Theme.gold;
                        caption: root.analyze-hovers ? "Analyze hovers: On" : "Analyze hovers: Off";
                        press => {root.analyze-hovers = !root.analyze-hovers; root.preview-key = ""; root.save-settings();}
                    } }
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
                    more := FlatAction {
                        width: 32px; accessible-label: "Options"; active: root.options-open;
                        press => { root.menu-index = root.site-index; root.options-open = true; keys.focus(); }
                        for i in 3 : Rectangle {
                            width: 4px; height: 4px; y: parent.height / 2 - 10px + i * 8px;
                            border-radius: 2px; background: more.ink;
                        }
                    }
                }
            }
            HorizontalLayout {
                spacing: 1px;
                Sidebar {
                    width: root.width / 6; heading: "ALLY"; rate: root.ally-rate; winrate: root.ally-winrate; accent: Theme.ally;
                    picks: root.allies; mix: root.ally-mix; selected: root.opponent ? -1 : root.filter; live: root.live;
                    inspect(key) => {root.inspect-pick(false,key);}
                    choose(i) => { root.select-side(false,i); } remove(i) => { root.remove(false,i); } stats(i) => {root.stats(false,i);}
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
                            Label { text: root.ready && !root.analysis ? root.rows.length + " recommendations" : "";
                                font-size: Theme.small; color: Theme.muted; horizontal-alignment: right; }
                            if !root.live : FlatAction { width: 90px; caption: "RESET DRAFT"; size: Theme.small; press => { root.reset(); } }
                        }
                    }
                    if root.save-error != "" : Label { text: root.save-error; color: #ff907d; height: 24px; }
                    if root.analysis : VerticalLayout {
                        spacing: 6px; vertical-stretch: 1;
                        HorizontalLayout {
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
                        if root.focus-key != "" : HorizontalLayout {
                            height: 32px; spacing: 5px;
                            Label { width: 75px; text: "Set role"; color: Theme.muted; }
                            for role[i] in ["Top", "Jungle", "Mid", "ADC", "Support"] : Chip {
                                caption: role; active: root.focus-role == i; press => {root.move-role(i);}
                            }
                            if root.live && root.role-edits : Chip { caption: "Reset roles"; width: 105px; press => {root.move-role(-1);} }
                        }
                        if root.focus-key != "" : Label { height: 19px; font-size: 12px; color: Theme.muted;
                            text: root.live ? "Local only · Choosing a filled role swaps picks. Reset roles restores this team’s assignments." : "Choose a role to move this pick. Choosing a filled role swaps the two champions.";
                        }
                        HorizontalLayout {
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
                        }
                        if root.category == 0 : HorizontalLayout { height: 30px; spacing: 4px;
                            Label { text: root.head-to-head ? "SAME ROLE" : "ALL ROLE PAIRS"; font-size: Theme.heading; font-weight: 600; }
                            for mode[i] in ["HEAD 2 HEAD", "ALL"] : AnalysisTab {
                                width: i == 0 ? 100px : 54px; size: Theme.small; caption: mode;
                                active: root.head-to-head == (i == 0); accent: root.team-color;
                                press => {root.head-to-head = i == 0; root.refresh();}
                            }
                        }
                        if root.category == 4 : Rectangle {
                            vertical-stretch: 1; background: Theme.primary; border-radius: 6px;
                            Label { x: 14px; y: 9px; height: 22px; width: parent.width - 28px; text: "SCALING  ·  GAME LENGTH IN MINUTES"; font-weight: 600; }
                            plot := Rectangle {
                                x: 88px; y: 46px; width: parent.width - 102px; height: max(1px,parent.height - 140px);
                                for period in 5 : Rectangle {
                                    x: period * plot.width / 5; y: 0px; width: plot.width / 5; height: plot.height + 86px;
                                    background: band.has-hover ? Theme.surface : transparent;
                                    band := TouchArea {}
                                }
                                for n[i] in [1,0,-1] : Rectangle {
                                    x: 0px; y: plot.height * i / 2; height: 1px; width: plot.width;
                                    background: i == 1 ? #777785 : Theme.border;
                                    Label { x: -85px; y: -10px; height: 20px; width: 72px; horizontal-alignment: right; color: Theme.muted; text: (50 + root.scale-span * n) + "%"; }
                                }
                                for duration[i] in ["0–20", "20–25", "25–30", "30–35", "35+"] : Rectangle {
                                    x: (i + 0.5) * plot.width / 5; y: 0px; width: 1px; height: plot.height; background: Theme.border;
                                    Label { width: 86px; x: -43px; y: plot.height + 10px; height: 21px; horizontal-alignment: center; text: duration; color: Theme.muted; }
                                    Label { width: 86px; x: -43px; y: plot.height + 37px; height: 21px; horizontal-alignment: center; text: root.ally-curve[i].label; color: Theme.ally; }
                                    Label { width: 86px; x: -43px; y: plot.height + 60px; height: 21px; horizontal-alignment: center; text: root.enemy-curve[i].label; color: Theme.opponent; }
                                }
                                Curve { points: root.ally-curve; tint: Theme.ally; }
                                Curve { points: root.enemy-curve; tint: Theme.opponent; }
                                Label { x: -81px; y: plot.height + 37px; height: 21px; width: 78px; text: "ALLY"; color: Theme.ally; font-weight: 600; }
                                Label { x: -81px; y: plot.height + 60px; height: 21px; width: 78px; text: "OPPONENT"; color: Theme.opponent; font-weight: 600; }
                            }
                        }
                        if root.category == 3 || root.category == 5 : Rectangle {
                            vertical-stretch: 1;
                            if root.insights.length == 0 : Label { horizontal-alignment: center; color: Theme.muted; text: "No notable trends yet. Add more picks to compare teams."; }
                            ListView {
                                visible: root.insights.length > 0;
                                for item in root.insights : Rectangle {
                                    height: 74px;
                                    card := Rectangle { height: parent.height - 6px; y: 0px; background: Theme.primary; border-radius: 5px;
                                        property <color> tint: item.direction > 0 ? Theme.gain : item.direction < 0 ? Theme.loss : Theme.ally;
                                        Rectangle { x: 0px; width: 3px; background: card.tint; }
                                        VerticalLayout { padding-left: 16px; padding-right: 12px; alignment: center; spacing: 4px;
                                            Label { text: item.title.to-uppercase(); font-weight: 700; color: card.tint; }
                                            Label { text: item.message; font-family: Theme.body; font-size: Theme.small; color: Theme.text; wrap: word-wrap; }
                                        }
                                    }
                                }
                            }
                        }
                        if root.category < 3 : Rectangle {
                            height: 24px;
                            AnalysisColumns { x: 0px; width: parent.width - 14px; header: true; category: root.category; opponent: root.opponent; }
                        }
                        if root.category < 3 : table-body := Rectangle {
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
                                    hover := TouchArea {}
                                }
                            }
                        }
                        Label { height: 42px; wrap: word-wrap; color: Theme.muted; font-size: 13px;
                            text: root.category == 5 ? "Pair effects use 30-day data and aren’t additive. Possible picks show pair fit, not full draft scores. pp = percentage points." : root.category == 4 ? "50% is each team’s own baseline, not its chance to win. Gaps mean there isn’t enough data for that time window." : root.category == 3 ? "Green favors the selected team; red flags a risk. Estimates change as picks come in. pp = percentage points." : "Impact is the adjusted winrate minus 50% in percentage points. Team winrate includes all pairs on both teams.";
                        }
                    }
                    if !root.analysis : VerticalLayout {
                        spacing: 4px; vertical-stretch: 1;
                    HorizontalLayout {
                        spacing: 4px; height: 32px;
                        ChampionSearch {
                            enabled: !root.settings-open;
                            changed has-focus => { root.draft-search-focused = self.has-focus; }
                            focus-request: root.search-request;
                            text <=> root.query; placeholder-text: "Search…  Ctrl+F"; edited => {root.refresh();}
                            key-pressed(event) => {
                                if event.modifiers.control || event.modifiers.alt || event.modifiers.meta { return reject; }
                                if event.text == Key.UpArrow || event.text == Key.DownArrow || event.text == Key.Return { return root.navigate(event); }
                                return reject;
                            }
                        }
                        for title[i] in ["All", "Top", "Jungle", "Mid", "ADC", "Support"] : FlatAction {
                            width: root.width < 1140px ? 36px : 42px;
                            caption: i == 0 ? "ALL" : ""; accessible-label: title;
                            active: root.filter == i - 1;
                            background: self.active ? Theme.border : self.hovered ? Theme.surface : transparent;
                            if i > 0 : RoleIcon { slot: i - 1; width: 26px; height: 26px; opacity: parent.active || parent.hovered ? 1 : 0.6;
                                animate opacity { duration: Theme.feedback; easing: ease-out; }
                            }
                            press => {root.filter = i - 1; root.refresh();}
                        }
                        if !root.opponent : Chip { width: 96px; caption: "★  Favorites"; active: root.pool-only; accent: Theme.gold; press => {root.pool-only = !root.pool-only; root.save-settings();} }
                        Chip { width: 46px; caption: "Ally"; active: !root.opponent; press => {root.select-side(false,-1);} }
                        Chip { width: 78px; caption: "Opponent"; active: root.opponent; accent: Theme.opponent; press => {root.select-side(true,-1);} }
                    }
                    Rectangle {
                        height: 28px;
                        headings := DraftColumns { x: 0px; width: parent.width - 14px; header: true;
                            show-advanced: root.show-advanced-winrates;
                            show-games: root.width >= 1330px; show-delta: root.width >= 1140px;
                        }
                        Rectangle { height: 1px; y: parent.height - 1px; background: Theme.border; }
                    }
                    Rectangle {
                        vertical-stretch: 1;
                        if root.rows.length == 0 : VerticalLayout {
                            alignment: center; spacing: 12px;
                            Label { text: !root.ready ? root.notice : root.pool-only && !root.opponent ? "No eligible favorites. Turn off Favorites only or edit your favorites in Settings." : "No eligible picks. Try another role or team."; wrap: word-wrap; horizontal-alignment: center; }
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
                                height: 46px; background: selected ? accent.with-alpha(0.2) : hovered ? Theme.surface : mod(i,2)==0 ? Theme.primary : Theme.background;
                                animate background { duration: Theme.feedback; easing: ease-out; }
                                if selected : Rectangle { x: 0px; width: 3px; background: parent.accent; }
                                DraftColumns { x: 0px; width: headings.width; entry: row;
                                    reveal: parent.selected || parent.hovered; star-hover: star.has-hover;
                                    show-advanced: root.show-advanced-winrates;
                                    show-games: headings.show-games; show-delta: headings.show-delta;
                                }
                                star := TouchArea { x: 0px; width: 37px; mouse-cursor: pointer; clicked => {root.favorite(row.key,row.slot);} }
                                hit := TouchArea { x: star.width; width: preview.x - self.x; mouse-cursor: pointer;
                                    changed has-hover => {
                                        root.hover-note = self.has-hover ? row.pick.name + (row.unavailable ? " · Not pickable" : "") + (row.banned ? " · Banned" : "") + " · " + row.games + " games · Δ " + row.delta
                                            + (row.duo.name == "" ? "" : " · With " + row.duo.name + " " + row.duo.exact)
                                            + (row.matchup.name == "" ? "" : " · Vs " + row.matchup.name + " " + row.matchup.exact) : "";
                                    }
                                    clicked => {
                                    if root.live {root.show-preview(row);} else {root.assign(row.key,row.slot);}
                                } }
                                preview := FlatAction { width: 60px; x: headings.width - self.width; caption: "Preview"; size: Theme.small; active: parent.selected || parent.hovered; background: self.hovered ? Theme.border : transparent; press => {root.show-preview(row);} }
                            }
                        }
                    }
                    Label { height: 32px; text: root.selected-row >= 0 ? (root.live ? "Enter: Preview" : "Enter: Pick · Ctrl+Enter: Preview") + " · Ctrl+D: Star · Esc: Back" : root.ready ? root.hover-note == "" ? root.notice : root.hover-note : ""; color: Theme.muted; font-size: 13px; }
                    }
                }
                Sidebar {
                    width: root.width / 6; heading: "OPPONENT"; rate: root.enemy-rate; winrate: root.enemy-winrate; accent: Theme.opponent;
                    picks: root.enemies; mix: root.enemy-mix; selected: root.opponent ? root.filter : -1; live: root.live;
                    inspect(key) => {root.inspect-pick(true,key);}
                    choose(i) => { root.select-side(true,i); } remove(i) => { root.remove(true,i); } stats(i) => {root.stats(true,i);}
                }
            }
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
                    padding: 18px; spacing: 6px;
                    HorizontalLayout { height: 34px;
                        Label { text: "DRAFT SETTINGS"; font-size: 24px; font-weight: 600; }
                        SettingButton { caption: "Close · Esc"; width: 94px; press => {root.close-settings();} }
                    }
                    if root.save-error != "" : Label { text: root.save-error; color: #ff907d; height: 20px; }
                    HorizontalLayout { height: 32px; spacing: 6px;
                        Label { text: "Risk level"; width: 145px; }
                        for level[i] in ["Very low", "Low", "Medium", "High", "Very high"] : SettingButton {
                            caption: level; active: root.risk == i; press => {root.risk = i; root.save-settings();}
                        }
                    }
                    Label { height: 18px; font-size: 13px; color: Theme.muted;
                        text: base.highlighted ? "Include individual champion strength in draft ratings."
                            : hovers.highlighted ? "Include other players’ hovers in live analysis. Your own hover is ignored."
                            : favorites.highlighted ? "Show favorites first for allies only. Scores and tiers stay the same."
                            : advanced.highlighted ? "Show component winrates (Champions, Matchups, Duos) in the draft table."
                            : "Lower risk gives less weight to results from small samples.";
                    }
                    HorizontalLayout { height: 32px; spacing: 6px;
                        Label { text: "Min. games / week"; width: 145px; }
                        for count in [1000, 2500, 5000, 7500] : SettingButton {
                            caption: count; active: root.min-games == count; press => {root.min-games = count; root.save-settings();}
                        }
                    }
                    HorizontalLayout { height: 32px; spacing: 6px;
                        base := SettingButton { caption: root.ignore-winrates ? "Base winrates: Off" : "Base winrates: On"; active: !root.ignore-winrates; press => {root.ignore-winrates = !root.ignore-winrates; root.save-settings();} }
                        hovers := SettingButton { caption: root.analyze-hovers ? "Analyze hovers: On" : "Analyze hovers: Off"; active: root.analyze-hovers; press => {root.analyze-hovers = !root.analyze-hovers; root.preview-key = ""; root.save-settings();} }
                        favorites := SettingButton { caption: root.favorites-first ? "Favorites first: On" : "Favorites first: Off"; active: root.favorites-first; press => {root.favorites-first = !root.favorites-first; root.save-settings();} }
                        advanced := SettingButton { caption: root.show-advanced-winrates ? "Advanced winrates: On" : "Advanced winrates: Off"; active: root.show-advanced-winrates; press => {root.show-advanced-winrates = !root.show-advanced-winrates; root.save-settings();} }
                    }
                    HorizontalLayout { height: 32px; spacing: 6px;
                        Label { text: "Unavailable in live select"; width: 178px; }
                        for mode[i] in ["Bottom", "In place", "Hidden"] : SettingButton {
                            caption: mode; active: root.unavailable-mode == i; press => {root.unavailable-mode = i; root.save-settings();}
                        }
                    }
                    HorizontalLayout { height: 32px; spacing: 6px;
                        Label { text: "Banned suggestions"; width: 178px; }
                        for mode[i] in ["Bottom", "In place", "Hidden"] : SettingButton {
                            caption: mode; active: root.ban-placement == i; press => {root.ban-placement = i; root.save-settings();}
                        }
                    }
                    if root.windows-desktop : HorizontalLayout { height: 32px; spacing: 6px;
                        SettingButton { caption: root.auto-minimize ? "Minimize in game: On" : "Minimize in game: Off"; active: root.auto-minimize; press => {root.auto-minimize = !root.auto-minimize; root.save-settings();} }
                        SettingButton { caption: root.startup-busy ? "Checking startup…" : root.startup-enabled ? "Start with Windows: On" : "Start with Windows: Off"; active: root.startup-enabled; press => {if !root.startup-busy {root.toggle-startup();}} }
                    }
                    HorizontalLayout { height: 32px; spacing: 6px;
                        SettingButton { caption: root.disable-lcu ? "League client integration: Off" : "League client integration: On"; active: !root.disable-lcu; press => {root.disable-lcu = !root.disable-lcu; root.save-settings();} }
                        if root.import-count > 0 : SettingButton { caption: "Import " + root.import-count + " favorites"; press => {root.import-favorites();} }
                    }
                    if root.startup-error != "" : Label { text: root.startup-error; color: #ff907d; height: 20px; }
                    Rectangle { height: 1px; background: Theme.border; }
                    HorizontalLayout { height: 34px; spacing: 10px;
                        Label { text: "FAVORITE CHAMPIONS"; font-size: Theme.heading; font-weight: 700; }
                        Label { text: root.pool-count + " saved for this role"; color: Theme.gold; horizontal-alignment: right; }
                        SettingButton { width: 150px; caption: root.pool-only ? "Favorites only: On" : "Favorites only: Off"; active: root.pool-only; accent: Theme.gold; press => {root.pool-only = !root.pool-only; root.save-settings();} }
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
                    Rectangle { vertical-stretch: 1;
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
