// Static contract of the OneBox tab strip in the Omarchy panel: the strip, the
// per-tab content gate, the keyboard routing, and the fact that a tab is a view
// of the report rather than a request. QML has no test runner, so these
// substring checks pin the load-bearing lines, as in plugin_qml.rs.
static PANEL: &str = include_str!("../omarchy/Panel.qml");
static CORE: &str = include_str!("../src/main.rs");

#[test]
fn the_strip_has_three_tabs_and_opens_on_the_summary() {
    assert!(
        PANEL.contains("readonly property var tabOrder: [\"resumo\", \"hourly\", \"daily\"]"),
        "the strip must name its three tabs in a fixed order so Left/Right can walk it"
    );
    assert!(
        PANEL.contains("readonly property string defaultTab: \"resumo\""),
        "the glance view is the default, not the last tab the user left open"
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
fn a_tab_change_is_a_view_and_never_a_request() {
    // fetchKey is the only thing that drives a fetch. If the active tab entered
    // it, every click on the strip would be a network call, the panel would
    // blank out on the first failure, and the cache key would change for content
    // that is already in memory.
    let key_start = PANEL.find("readonly property string fetchKey:")
        .expect("fetchKey must exist");
    let key_end = PANEL.find("onFetchKeyChanged").expect("onFetchKeyChanged must exist");
    assert!(
        !PANEL[key_start..key_end].contains("activeTab"),
        "the active tab must not be part of the request key"
    );

    let setter_start = PANEL.find("function setTab(name) {").expect("setTab must exist");
    // str::find takes no start offset: searching from setter_start means
    // searching inside the slice that starts there. Otherwise "\n  }" matches
    // the first brace of the file, the end lands before the start, and the
    // assertion is vacuous.
    let rest = &PANEL[setter_start..];
    let setter_body = &rest[..rest.find("\n  }").expect("setTab must have its closing brace")];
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
fn the_strip_survives_an_empty_section_and_an_error() {
    // A tab that disappears when its data is empty moves the row the user is
    // aiming at, and an error payload would take the navigation with it. So the
    // strip carries all three names unconditionally, and every empty section
    // still renders a line.
    assert!(
        PANEL.contains("model: root.tabOrder"),
        "the strip must repeat the tab names, not the entries that happen to exist"
    );
    assert!(
        PANEL.contains("Item {\n            width: parent.width\n            height: tabStrip.implicitHeight"),
        "the strip itself must carry no data gate"
    );
    for tab in ["resumo", "hourly", "daily"] {
        assert!(
            PANEL.contains(&format!("active: root.activeTab === \"{tab}\"")),
            "only the active tab may be instantiated"
        );
    }
    for section in ["resumoRows()", "hourlyEntries", "dailyEntries"] {
        assert!(
            PANEL.contains(&format!(
                "visible: root.hasData && root.{section}.length === 0 && root.errorMessage === \"\"",
                section = section
            )),
            "an empty section must still answer with a placeholder, and an error must win over it"
        );
    }
    assert!(
        PANEL.contains("visible: root.errorMessage !== \"\""),
        "the error block must stay visible, inside the content area"
    );
}

#[test]
fn the_hero_stays_outside_the_tabs() {
    // OneBox keeps the hero and the footer fixed and swaps only the middle. A
    // hero that changes with the tab is a different widget.
    let hero_start = PANEL.find("---- Hero: big glyph").expect("the hero block must exist");
    let strip_start = PANEL.find("---- Tab strip").expect("the tab strip must exist");
    assert!(
        !PANEL[hero_start..strip_start].contains("activeTab"),
        "the hero must not be gated by the active tab"
    );
    assert!(
        PANEL.contains("visible: root.hasData || root.editingLocation"),
        "the hero's gate must stay as it was"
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
    // The panel asks for the widest range the core publishes, and the daily tab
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
        "the daily label must follow the entries, not the request"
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
    // surface a tab can be exposed on.
    assert!(
        PANEL.contains("function tab(name: string): void { root.setTab(name) }"),
        "IPC must expose the same validating setter as the click does, with a typed \
         argument — quickshell 0.3.2 rejects an untyped (QVariant) argument across IPC \
         and never registers the function"
    );
}
