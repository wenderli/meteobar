// Static contract of the OneBox tab strip in the Omarchy panel: the strip, the
// series gate, the keyboard routing, and the fact that a tab is a view of the
// report rather than a request. QML has no test runner, so these substring
// checks pin the load-bearing lines, as in plugin_qml.rs.
static PANEL: &str = include_str!("../omarchy/Panel.qml");
static CORE: &str = include_str!("../src/main.rs");

#[test]
fn the_strip_has_three_series_tabs_and_opens_on_temperature() {
    assert!(
        PANEL.contains("readonly property var tabOrder: [\"temp\", \"chuva\", \"vento\"]"),
        "the strip must name its three series in a fixed order so Left/Right can walk it"
    );
    assert!(
        PANEL.contains("readonly property string defaultTab: \"temp\""),
        "the chart opens on the series the user glances at first"
    );
    assert!(
        PANEL.contains("property string activeTab: defaultTab"),
        "activeTab must start at defaultTab"
    );
    assert!(
        PANEL.contains("function setTab(name)"),
        "the name must go through one validating setter"
    );
    assert!(
        PANEL.contains("if (tabOrder.indexOf(name) < 0) return"),
        "an unknown tab (a typo over IPC) must keep the current view"
    );
}

#[test]
fn the_strip_labels_the_three_series_in_portuguese() {
    let start = PANEL
        .find("function tabLabel(name) {")
        .expect("tabLabel must exist");
    let rest = &PANEL[start..];
    let body = &rest[..rest
        .find("\n  }")
        .expect("tabLabel must have its closing brace")];
    assert!(!body.is_empty(), "the slice must capture a real body");
    for label in ["Temperatura", "Chuva", "Vento"] {
        assert!(
            body.contains(&format!("return \"{label}\"")),
            "the strip labels must be the three series: {label}"
        );
    }
    // The old labels belonged to views that are no longer tabs.
    assert!(
        !PANEL.contains("\"Por hora\""),
        "the summary/day labels must not survive as tab labels"
    );
}

#[test]
fn a_tab_change_is_a_view_and_never_a_request() {
    // fetchKey is the only thing that drives a fetch. If the active tab entered
    // it, every click on the strip would be a network call, the panel would
    // blank out on the first failure, and the cache key would change for content
    // that is already in memory.
    let key_start = PANEL
        .find("readonly property string fetchKey:")
        .expect("fetchKey must exist");
    let key_end = PANEL
        .find("onFetchKeyChanged")
        .expect("onFetchKeyChanged must exist");
    assert!(
        !PANEL[key_start..key_end].contains("activeTab"),
        "the active tab must not be part of the request key"
    );

    let setter_start = PANEL
        .find("function setTab(name) {")
        .expect("setTab must exist");
    // str::find takes no start offset: searching from setter_start means
    // searching inside the slice that starts there. Otherwise "\n  }" matches
    // the first brace of the file, the end lands before the start, and the
    // assertion is vacuous.
    let rest = &PANEL[setter_start..];
    let setter_body = &rest[..rest
        .find("\n  }")
        .expect("setTab must have its closing brace")];
    assert!(
        !setter_body.is_empty(),
        "the slice must capture a real body, not an empty range"
    );
    assert!(
        setter_body.contains("root.activeTab"),
        "the slice must be the setter body itself"
    );
    assert!(
        !setter_body.contains("refresh"),
        "switching a tab must not fetch"
    );
}

#[test]
fn only_the_chart_reads_the_active_tab() {
    // OneBox keeps everything fixed and swaps only the middle. So the strip is
    // the only reader of activeTab besides the chart, and the summary, the days
    // band and the footer cannot be gated by it: a chart that changes the days
    // band is a different widget.
    let hero_start = PANEL
        .find("---- Hero: big glyph")
        .expect("the hero block must exist");
    let strip_start = PANEL
        .find("---- Tab strip")
        .expect("the tab strip must exist");
    let chart_start = PANEL
        .find("---- Chart: the series the strip selects")
        .expect("the chart block must exist");
    let days_start = PANEL
        .find("---- Days band: fixed below the chart")
        .expect("the days band must exist as a fixed block");
    let footer_start = PANEL
        .find("---- Footer: error (if any)")
        .expect("the footer must exist");

    assert!(
        hero_start < strip_start,
        "the hero must sit above the strip"
    );
    assert!(
        strip_start < chart_start,
        "the chart must sit below the strip"
    );
    assert!(
        chart_start < days_start,
        "the days band must sit below the chart"
    );
    assert!(
        days_start < footer_start,
        "the footer must sit below the days band"
    );

    assert!(
        PANEL[strip_start..chart_start].contains("model: root.tabOrder"),
        "the strip must repeat the series names, not the entries that happen to exist"
    );
    assert!(
        PANEL[hero_start..strip_start].contains("---- Summary: fixed above the strip"),
        "the current-conditions summary must be a fixed block, not a tab"
    );
    for fixed in [
        hero_start..strip_start,
        days_start..footer_start,
        footer_start..PANEL.len(),
    ] {
        assert!(
            !PANEL[fixed].contains("activeTab"),
            "a fixed block must not be gated by the active tab"
        );
    }
    assert!(
        PANEL[chart_start..days_start].contains("property string series: root.activeTab"),
        "the chart is the only block the strip changes"
    );
    assert!(
        PANEL.contains("visible: root.hasData || root.editingLocation"),
        "the hero's gate must stay as it was"
    );
}

#[test]
fn the_chart_draws_the_selected_series_with_the_published_palette() {
    // Thresholds and colours live in the core (AGENTS.md rule 7): the panel reads
    // the roles it asked for and never invents a colour, so a theme that changes
    // its gauge colour cannot quietly recolour the chart.
    assert!(
        PANEL.contains("Canvas {"),
        "the series must be drawn, not spelled out"
    );
    assert!(
        PANEL.contains("onPaint:"),
        "Canvas paints only through onPaint"
    );
    for role in ["chart_line", "chart_fill", "chart_wind"] {
        assert!(
            PANEL.contains(&format!("corePalette.{role}")),
            "the chart must read its own palette role {role}"
        );
    }
    assert!(
        PANEL.contains("if (!root.panelColored) return Qt.darker(root.fg, 1.55)"),
        "monochrome must win inside the drawing too"
    );
    assert!(
        PANEL.contains("rampColor(corePalette.precip_ramp"),
        "the rain series must use the published ramp, the same way the rest of the panel does"
    );
    assert!(
        !has_hex(PANEL),
        "no hardcoded hex in the panel: a hex literal breaks on a light theme and on monochrome"
    );
}

#[test]
fn the_wind_arrow_points_where_the_wind_goes() {
    // Open-Meteo reports the direction the wind comes FROM (0 = from the north),
    // so the arrow is 180 degrees off the published value. The core publishes the
    // number; the panel decides how it is drawn.
    assert!(
        PANEL.contains("wind_direction_deg"),
        "the wind series must draw the direction"
    );
    assert!(
        PANEL.contains("wind_speed"),
        "the wind series must draw the speed"
    );
    assert!(
        PANEL.contains("+ 180"),
        "the arrow must invert the reported degrees: it points where the wind goes"
    );
    assert!(
        PANEL.contains("ctx.rotate(((entry.wind_direction_deg + 180 - 90) % 360) * Math.PI / 180.0)"),
        "Canvas rotate(0) draws along +x, which is EAST on screen: the drawing angle is the \
         bearing (published value + 180) minus 90, otherwise every arrow is a quarter turn off the wind"
    );
    // QML cannot measure text inside onPaint, so the values stay Text items:
    // a value drawn by the Canvas could not be aligned with its mark.
    assert!(
        !PANEL.contains("fillText"),
        "the chart must not draw text inside Canvas"
    );
    assert!(
        PANEL.contains(
            "y: root.valueY(root.chartValue(cell.modelData)) - cellValue.implicitHeight - Style.space(2)"
        ),
        "the value label must sit on the same scale the drawing uses"
    );
}

#[test]
fn each_series_states_its_own_scale() {
    // Rain is an absolute percentage: a 20 % day inside a dry set must still read
    // as 20 %. Temperature and wind are relative to the values this payload
    // carries, so a calm week is not flattened by an absolute range.
    assert!(
        PANEL.contains("if (root.activeTab === \"chuva\") return { lo: 0, hi: 100 }"),
        "rain must scale on the absolute percentage"
    );
    assert!(
        PANEL.contains("if (lo >= hi) return { lo: 0, hi: 1 }"),
        "a set with no values must not divide by a zero span"
    );
    assert!(
        PANEL.contains("var pad = (hi - lo) * 0.12"),
        "temperature and wind need padding so the line and the arrow are not glued to the edges"
    );
}

#[test]
fn an_empty_series_still_answers_and_an_error_wins() {
    assert!(
        PANEL.contains(
            "visible: root.hasData && root.hourlyEntries.length === 0 && root.errorMessage === \"\""
        ),
        "an empty chart must still answer with a placeholder, and an error must win over it"
    );
    assert!(
        PANEL.contains(
            "visible: root.hasData && root.resumoRows().length === 0 && root.errorMessage === \"\""
        ),
        "the fixed summary must still answer when it has no rows"
    );
    assert!(
        PANEL.contains("visible: root.errorMessage !== \"\""),
        "the error block must stay visible, inside the content area"
    );
    assert!(
        PANEL.contains("model: root.hourlyEntries"),
        "the chart must repeat the hours the payload carries"
    );
}

#[test]
fn tab_navigation_stays_on_the_keys_that_already_mean_navigation() {
    // Tab/Backtab are the shell's panel cycle; the strip is reached with
    // Left/Right, which the host key catcher reports through moveRequested.
    assert!(
        PANEL.contains("onTabRequested: function(direction) { root.switchPanel(direction) }"),
        "Tab/Backtab must keep switching panels"
    );
    assert!(
        PANEL.contains("onMoveRequested: function(dx, dy) { if (dx !== 0) root.stepTab(dx) }"),
        "Left/Right must walk the strip"
    );
    assert!(
        PANEL.contains("blocked: root.editingLocation"),
        "while the location field is open the single-key handlers must stay silent"
    );
    assert!(
        PANEL.contains("if (t === \"r\") root.refresh()"),
        "r must keep refreshing"
    );
}

#[test]
fn closing_returns_to_the_default_tab() {
    assert!(
        PANEL.contains("if (!opened) root.setTab(root.defaultTab)"),
        "a panel reopened for a glance must not land on the tab the last reading left open"
    );
}

#[test]
fn the_days_request_cannot_exceed_what_the_core_accepts() {
    // The panel asks for the widest range the core publishes, and the days band
    // labels the entries the payload actually carries. The cap lives in clap: the
    // QML constant is a request, not a permission, so a request wider than the
    // cap is a rejected argv (an error payload), never a longer forecast. Both
    // sides are pinned here and must move together in the same commit.
    assert!(
        PANEL.contains("\"--days\", root.tabDays"),
        "buildCmd must use the tab constant rather than a literal"
    );
    assert!(
        PANEL.contains("readonly property string tabDays: \"10\""),
        "10 is the widest the core accepts"
    );
    assert!(
        CORE.contains("range(1..=10)"),
        "the core's cap must stay the source of truth"
    );
    assert!(
        PANEL.contains("function tabLabel(name)"),
        "the strip must still read its labels through one function"
    );
}

#[test]
fn the_readme_declares_the_same_days_cap_as_the_core() {
    // The README is the only surface that declares the range to users: --help
    // prints the default, never the cap. Both numbers are read from the files
    // rather than hardcoded here, so a README that drifts from clap's cap fails
    // instead of promising a window the binary rejects.
    let row = include_str!("../README.md")
        .lines()
        .find(|line| line.contains("`--days <N>`"))
        .expect("the configuration table must document --days");
    let columns: Vec<String> = row
        .split('|')
        .map(|column| column.trim().to_string())
        .collect();

    let attr = CORE[..CORE
        .find("\n    days: u8")
        .expect("--days must be a clap arg")]
        .lines()
        .last()
        .expect("the --days attribute line must precede the arg")
        .to_string();
    // "value_parser!(u8)" carries a digit of its own, so the default and the cap
    // are read on either side of it instead of from the whole attribute line.
    let parser_at = attr
        .find("value_parser")
        .expect("the cap must come from a value_parser");
    let range_at = attr
        .find("range(")
        .expect("clap must declare a range for --days");

    fn numbers(text: &str) -> Vec<u32> {
        text.split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<u32>().unwrap())
            .collect()
    }

    assert_eq!(
        numbers(&columns[2]),
        numbers(&attr[range_at..]),
        "the documented range must equal the cap clap accepts"
    );
    assert_eq!(
        numbers(&columns[3]),
        numbers(&attr[..parser_at]),
        "the documented default must equal clap's default_value_t"
    );
}

#[test]
fn the_strip_is_reachable_over_ipc() {
    // The base ShellIpc exposes only open/close/show/hide/toggle, and manageIpc:
    // false turns that handler off, so the plugin's own handler is the only
    // surface a tab can be exposed on. The three series names are the whole
    // vocabulary: the old view names are not accepted, so a script that still
    // calls tab("resumo") fails loudly instead of silently keeping the view.
    assert!(
        PANEL.contains("function tab(name: string): void { root.setTab(name) }"),
        "IPC must expose the same validating setter as the click does, with a typed \
         argument — quickshell 0.3.2 rejects an untyped (QVariant) argument across IPC \
         and never registers the function"
    );
    // The whole vocabulary is the strip itself, read from the file rather than
    // assumed: the old view names must not be accepted, so a script that still
    // calls tab("resumo") fails loudly instead of silently keeping the view.
    let order_at = PANEL
        .find("readonly property var tabOrder: [")
        .expect("tabOrder must exist");
    // str::find takes no start offset: search inside the slice that starts there.
    let rest = &PANEL[order_at..];
    let order_line = &rest[..rest.find(']').expect("tabOrder must close")];
    let names: Vec<String> = order_line
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|name| name.to_string())
        .collect();
    assert_eq!(
        names,
        vec!["temp", "chuva", "vento"],
        "the strip must carry only the three series names"
    );
}

/// A hex literal in the panel is a colour the theme cannot change: scan for `#`
/// followed by hex digits rather than trusting a substring.
fn has_hex(text: &str) -> bool {
    let bytes = text.as_bytes();
    for (i, byte) in bytes.iter().enumerate() {
        if *byte != b'#' {
            continue;
        }
        let mut hex = 0;
        for &b in &bytes[i + 1..] {
            if b.is_ascii_hexdigit() {
                hex += 1;
            } else {
                break;
            }
        }
        if matches!(hex, 3 | 6 | 8) {
            return true;
        }
    }
    false
}
