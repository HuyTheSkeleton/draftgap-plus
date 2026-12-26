slint::slint! {
    #[edition = "1.19"]
    import { ComboBox, LineEdit, ListView, Palette } from "std-widgets.slint";
    export struct Portrait { sheet: image, sx: int, sy: int, w: int, h: int }
    export struct Pick { name: string, role: string, icon: Portrait }
    export struct Row { key: string, slot: int, pick: Pick, tier: string, games: string, delta: string, rate: string, positive: bool }

    export struct DamageMix { physical: float, magic: float, legend: string }
    export struct Metric { title: string, value: string, direction: int }
    export struct Detail { first: Pick, second: Pick, relation: string, games: string, impact: Metric }
    component Label inherits Text {
        color: #e8e8eb; font-size: 14px; vertical-alignment: center;
        overflow: elide;
    }
    component Chip inherits Rectangle {
        in property <string> caption;
        in property <bool> active;
        in property <color> accent: #9dbaff;
        callback press();
        height: 32px; min-width: 42px; border-radius: 5px;
        background: active ? accent.with-alpha(0.16) : hit.has-hover ? #333338 : #202023;
        border-width: 1px; border-color: active ? accent.with-alpha(0.6) : #303035;
        Label { text: root.caption; horizontal-alignment: center; font-size: 13px; color: root.active ? root.accent : #dedee3; }
        hit := TouchArea { mouse-cursor: pointer; clicked => { root.press(); } }
    }
    component Avatar inherits Rectangle {
        in property <Portrait> icon;
        background: #2c2c31; border-radius: 5px; clip: true;
        if root.icon.w > 0 : Image {
            source: root.icon.sheet; source-clip-x: root.icon.sx; source-clip-y: root.icon.sy;
            source-clip-width: root.icon.w; source-clip-height: root.icon.h;
            width: parent.width; height: parent.height; image-fit: cover;
        }
    }
    component Value inherits Label {
        in property <Metric> metric;
        text: metric.value; font-weight: 700;
        color: metric.direction > 0 ? #64dba1 : metric.direction < 0 ? #ff8085 : #d4d4da;
    }
    component Identity inherits Rectangle {
        in property <Pick> pick;
        HorizontalLayout {
            spacing: 9px;
            VerticalLayout { alignment: center; Avatar { width: 34px; height: 34px; icon: root.pick.icon; } }
            VerticalLayout {
                alignment: center;
                Label { text: root.pick.name; font-weight: 600; }
                Label { text: root.pick.role; font-size: 12px; color: #aaaab3; }
            }
        }
    }
    component Sidebar inherits Rectangle {
        in property <DamageMix> mix;
        in property <[Pick]> picks;
        in property <string> heading;
        in property <string> rate;
        in property <color> accent;
        in property <int> selected;
        in property <bool> live;
        callback choose(int);
        callback remove(int);
        callback stats(int);
        background: #141414;
        VerticalLayout {
            spacing: 2px;
            Rectangle {
                height: 5px; background: root.mix.legend == "" ? root.accent : #ededf1;
                Rectangle { x: 0px; width: parent.width * root.mix.physical; background: #ef5353; }
                Rectangle { x: parent.width * root.mix.physical; width: parent.width * root.mix.magic; background: #488cff; }
            }
            VerticalLayout {
                height: 113px; alignment: center; spacing: 3px;
                Label { text: root.heading; font-size: 20px; font-weight: 600; horizontal-alignment: center; }
                Label { text: root.rate; font-size: 31px; color: root.accent; horizontal-alignment: center; }
                if root.mix.legend != "" : Label { text: root.mix.legend; font-size: 11px; color: #cccdd5; horizontal-alignment: center; }
            }
            for p[i] in root.picks : Rectangle {
                vertical-stretch: 1; min-height: 78px;
                background: root.selected == i ? root.accent.with-alpha(0.13) : area.has-hover ? #242426 : #1b1b1e;
                area := TouchArea { mouse-cursor: pointer; clicked => { root.choose(i); } }
                VerticalLayout {
                    alignment: center; spacing: 7px; padding-left: 12px; padding-right: 12px;
                    HorizontalLayout {
                        spacing: 8px;
                        Avatar { width: 35px; height: 35px; icon: p.icon;
                            if p.name == "" : Label { text: "+"; font-size: 21px; horizontal-alignment: center; color: #97979f; }
                        }
                        VerticalLayout {
                            Label { text: p.role; color: root.accent; font-size: 12px; }
                            Label { text: p.name == "" ? "Open slot" : p.name; color: p.name == "" ? #93939d : #fafafa; font-weight: 600; }
                        }
                    }
                    if p.name != "" : HorizontalLayout {
                        spacing: 6px;
                        Chip { caption: "Build ↗"; press => { root.stats(i); } }
                        if !root.live : Chip { width: 42px; caption: "×"; press => { root.remove(i); } }
                    }
                }
            }
        }
    }
    export component DraftWindow inherits Window {
        init => { Palette.color-scheme = ColorScheme.dark; }
        title: "DraftGap+  •  Draft"; background: #101010;
        preferred-width: 1220px; preferred-height: 790px; min-width: 980px; min-height: 635px;
        in property <[Row]> rows;
        in property <DamageMix> ally-mix;
        in property <DamageMix> enemy-mix;
        in property <[Metric]> metrics;
        in property <[Detail]> details;
        in property <string> preview-title;
        in-out property <bool> analysis;
        in-out property <string> preview-key;
        in-out property <int> preview-slot: -1;
        in-out property <int> category: 0;
        function show-preview(row: Row) {
            root.preview-key = row.key; root.preview-slot = row.slot;
            root.analysis = true; root.category = 0; root.refresh();
        }
        in property <[Pick]> allies;
        in property <[Pick]> enemies;
        in property <[string]> sites;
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
        out property <string> provider: site.current-value;
        callback received();
        callback retry();
        callback refresh();
        callback assign(string,int);
        callback remove(bool,int);
        callback reset();
        callback stats(bool,int);
        function select-side(enemy: bool, slot: int) {
            root.preview-key = ""; root.analysis = false;
            root.opponent = enemy; root.filter = slot; root.query = ""; root.refresh();
        }
        VerticalLayout {
            x: 0px; y: 0px; width: root.width; height: root.height;
            Rectangle {
                height: 54px; background: #19191b;
                HorizontalLayout {
                    padding-left: 20px; padding-right: 20px; spacing: 15px; alignment: stretch;
                    Label { text: "DraftGap+"; font-weight: 800; font-size: 21px; width: 122px; }
                    Label { text: root.patch; color: #a0a0aa; }
                    Label { text: root.connection; color: root.live ? #66e3ad : #b8b8c1; horizontal-alignment: right; min-width: 220px; }
                    VerticalLayout { alignment: center; site := ComboBox { width: 133px; model: root.sites; current-index: 0; } }
                }
            }
            HorizontalLayout {
                spacing: 1px;
                Sidebar {
                    width: root.width / 6; heading: "ALLY"; rate: root.ally-rate; accent: #78afff;
                    picks: root.allies; mix: root.ally-mix; selected: root.opponent ? -1 : root.filter; live: root.live;
                    choose(i) => { root.select-side(false,i); } remove(i) => { root.remove(false,i); } stats(i) => {root.stats(false,i);}
                }
                VerticalLayout {
                    horizontal-stretch: 4; padding-left: 15px; padding-right: 15px; spacing: 10px;
                    HorizontalLayout {
                        height: 50px; spacing: 10px;
                        VerticalLayout { alignment: center; Chip { width: 72px; caption: "Draft"; active: !root.analysis; press => {root.analysis = false; root.preview-key = ""; root.refresh();} } }
                        if root.ready : VerticalLayout { alignment: center; Chip { width: 126px; caption: "Draft Analysis"; active: root.analysis; press => {root.analysis = true; root.preview-key = ""; root.refresh();} } }
                        Label { text: root.ready && !root.analysis ? root.rows.length + " recommendations" : ""; color: #a4a4af; }
                        if !root.live : VerticalLayout { alignment: center; Chip { width: 100px; caption: "Reset draft"; press => {root.reset();} } }
                    }
                    if root.analysis : VerticalLayout {
                        spacing: 12px; vertical-stretch: 1;
                        HorizontalLayout {
                            height: 34px; spacing: 7px;
                            Label { text: root.preview-title == "" ? "Current draft" : root.preview-title; font-weight: 600; font-size: 16px; }
                            if root.preview-title != "" : Chip { caption: "Clear preview"; width: 112px; press => {root.preview-key = ""; root.refresh();} }
                            for side[i] in ["Ally", "Opponent"] : Chip {
                                width: 90px; caption: side; active: root.opponent == (i == 1); accent: i == 0 ? #78afff : #ff8288;
                                press => { root.opponent = i == 1; root.preview-key = ""; root.refresh(); }
                            }
                        }
                        HorizontalLayout {
                            height: 84px; spacing: 6px;
                            for metric[i] in root.metrics : Rectangle {
                                border-radius: 6px; background: i == 3 ? #202939 : #1c1c20;
                                VerticalLayout { alignment: center; spacing: 6px;
                                    Label { text: metric.title; horizontal-alignment: center; color: #b9baca; font-size: 13px; }
                                    Value { metric: metric; horizontal-alignment: center; font-size: 22px; }
                                }
                            }
                        }
                        HorizontalLayout { spacing: 6px; height: 32px;
                            for title[i] in ["Matchups", "Duos", "Champions"] : Chip { caption: title; active: root.category == i; press => {root.category = i; root.refresh();} }
                        }
                        HorizontalLayout { height: 20px; spacing: 10px; padding-left: 12px; padding-right: 25px;
                            Label { text: root.category == 0 ? "Champion vs. opponent" : root.category == 1 ? "Champion synergy" : "Champion strength"; color: #aaaab3; }
                            Label { text: root.category == 2 ? "Patch games" : "30-day games"; width: 105px; horizontal-alignment: right; color: #aaaab3; }
                            Label { text: "Impact"; width: 85px; horizontal-alignment: right; color: #aaaab3; }
                        }
                        Rectangle {
                            vertical-stretch: 1;
                            if root.details.length == 0 : Label { horizontal-alignment: center; color: #aaaab3;
                                text: root.category == 0 ? "Pick a champion on each side to compare matchups." : root.category == 1 ? "Pick two champions on this team to see synergy." : "Pick a champion to see individual strength.";
                            }
                            ListView {
                                visible: root.details.length > 0;
                                for line[i] in root.details : Rectangle {
                                    height: 58px; background: mod(i,2) == 0 ? #1c1c1f : #161618;
                                    HorizontalLayout { padding-left: 12px; padding-right: 12px; spacing: 10px;
                                        Identity { pick: line.first; horizontal-stretch: 1; }
                                        if line.relation != "" : Label { width: 24px; text: line.relation; horizontal-alignment: center; color: #92939f; }
                                        if line.relation != "" : Identity { pick: line.second; horizontal-stretch: 1; }
                                        Label { text: line.games; width: 105px; horizontal-alignment: right; color: #b2b2be; }
                                        Value { metric: line.impact; width: 85px; horizontal-alignment: right; }
                                    }
                                }
                            }
                        }
                        Label { height: 42px; wrap: word-wrap; color: #ababba; font-size: 13px;
                            text: "Impact is measured against 50% in percentage points. Pair scores account for champion strength. Overall includes both teams.";
                        }
                    }
                    if !root.analysis : VerticalLayout {
                        spacing: 10px; vertical-stretch: 1;
                    HorizontalLayout {
                        spacing: 7px; height: 34px;
                        LineEdit { text <=> root.query; placeholder-text: "Search champion…"; edited => {root.refresh();} }
                        Chip { width: 72px; caption: "Ally"; active: !root.opponent; press => {root.select-side(false,-1);} }
                        Chip { width: 102px; caption: "Opponent"; active: root.opponent; accent: #ff8787; press => {root.select-side(true,-1);} }
                    }
                    HorizontalLayout {
                        spacing: 5px; height: 34px;
                        for title[i] in ["All", "Top", "Jungle", "Mid", "ADC", "Support"] : Chip {
                            caption: title; active: root.filter == i - 1; press => {root.filter = i - 1; root.refresh();}
                        }
                    }
                    HorizontalLayout {
                        height: 25px; padding-left: 9px; padding-right: 20px; spacing: 6px;
                        Label { text: "Tier"; width: 44px; color: #aaaab3; }
                        Label { text: "Role"; width: 70px; color: #aaaab3; }
                        Label { text: "Champion"; color: #aaaab3; }
                        if root.width >= 1090px : Label { text: "Games"; width: 78px; horizontal-alignment: right; color: #aaaab3; }
                        Label { text: "Delta"; width: 80px; horizontal-alignment: right; color: #aaaab3; }
                        Label { text: "Winrate"; width: 84px; horizontal-alignment: right; color: #aaaab3; }
                        Rectangle { width: 70px; }
                    }
                    Rectangle {
                        vertical-stretch: 1;
                        if root.rows.length == 0 : VerticalLayout {
                            alignment: center; spacing: 12px;
                            Label { text: root.ready ? "No eligible picks. Try another role or team." : root.notice; wrap: word-wrap; horizontal-alignment: center; }
                            if root.failed : Chip { caption: "Retry download"; press => {root.retry();} }
                        }
                        ListView {
                            visible: root.rows.length > 0;
                            for row[i] in root.rows : Rectangle {
                                height: 46px; background: hit.has-hover ? #2a303b : mod(i,2)==0 ? #1c1c1f : #161618;
                                HorizontalLayout {
                                    padding-left: 9px; padding-right: 9px; spacing: 6px;
                                    Label { width: 44px; text: row.tier; font-weight: 800; font-size: 17px;
                                        color: row.tier == "S+" ? #ca82ff : row.tier == "S" ? #ff6363 : row.tier == "A" ? #ff994d : row.tier == "B" ? #f5cd4c : row.tier == "C" ? #55d68a : #9797a1;
                                    }
                                    Label { width: 70px; text: row.pick.role; color: #bbbcc6; }
                                    VerticalLayout { alignment: center; Avatar { width: 32px; height: 32px; icon: row.pick.icon; } }
                                    Label { text: row.pick.name; font-weight: 600; }
                                    if root.width >= 1090px : Label { text: row.games; width: 78px; horizontal-alignment: right; color: #a3a3af; }
                                    Label { text: row.delta; width: 80px; horizontal-alignment: right; color: row.positive ? #64dba1 : #ff8085; }
                                    Label { text: row.rate; width: 84px; horizontal-alignment: right; font-weight: 700; }
                                    Rectangle { width: 70px; }
                                }
                                hit := TouchArea { width: parent.width - 84px; mouse-cursor: pointer; clicked => {
                                    if root.live {root.show-preview(row);} else {root.assign(row.key,row.slot);}
                                } }
                                Chip { width: 70px; x: parent.width - 79px; y: 7px; caption: "Preview"; press => {root.show-preview(row);} }
                            }
                        }
                    }
                    Label { height: 32px; text: root.ready ? root.notice : ""; color: #aaaab5; font-size: 13px; }
                    }
                }
                Sidebar {
                    width: root.width / 6; heading: "OPPONENT"; rate: root.enemy-rate; accent: #ff8288;
                    picks: root.enemies; mix: root.enemy-mix; selected: root.opponent ? root.filter : -1; live: root.live;
                    choose(i) => { root.select-side(true,i); } remove(i) => {root.remove(true,i);} stats(i) => {root.stats(true,i);}
                }
            }
        }
    }
}
