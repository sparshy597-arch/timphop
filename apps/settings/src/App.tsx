import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  type Appearance,
  type Config,
  type DockPosition,
  type DockDensity,
  type DockApps,
  type DockAutoHideSpeed,
  type DockHidingMode,
  type IconStyle,
  type GenieSpeed,
  type MascotCharacter,
  type IslandStyle, type IslandPosition, type PlayerStyle,
  type UsageGrouping, type UsageGauge,
  type Language,
  type UpdateInfo,
  type WindowsPreferences,
  type WindowPreviews,
  ICON_SIZE,
  DOCK_EDGE_GAP,
  DOCK_WINDOW_GAP,
  USAGE_SPACING,
  USAGE_INNER_SPACING,
  MAX_MAGNIFIED_SIZE,
  type IconProblem,
  type MenuBarIcon,
  menuIconPreview,
  pickMenuIcon,
  checkUpdate,
  defaultConfig,
  getAutostart,
  initialSection,
  openAnimationSettings,
  loadWindowsPreferences,
  installUpdate,
  loadConfig,
  loadWallpaperPreview,
  logError,
  takeSettingsTarget,
  openReleaseNotes,
  diagnostics,
  importSettings,
  pickClockTarget,
  pickFolder,
  type WinIslandSettings,
  loadWinIslandSettings,
  saveWinIslandSettings,
  saveConfig,
  setAutostart,
} from "./config";
import { Card, FeatureTile, FeatureTiles, Row, Segmented, Select, Slider, SubRow, Toggle, VisualChoices } from "./controls";
import {
  AccessoriesTilePreview, DisplaysTilePreview, DockClockPreview, DockDensityPreview, DockItemPreview, DockPreview, dockWidgets, HidingPreview, HoverPreview,
  IslandPreview, MascotPreview, MenuIconPreview, MonitorTilePreview, MusicTilePreview, MusicVisualizerPreview, NotificationsTilePreview, PlayerStylePreview, SettingIcon,
  SpeedPreview, ThemePreview, UsageGaugePreview, UsageTilePreview, IconStylePreview, TintSwatches,
} from "./visuals";
import { type SectionId, SectionIcon } from "./icons";
import { SearchSection } from "./SearchSection";
import { UpdateBanner } from "./UpdateBanner";
import { WallpaperGallery } from "./WallpaperGallery";
import { WeatherSettings } from "./WeatherSettings";
import { type Texts, LANGUAGE_OPTIONS, resolveLanguage, textsFor } from "./i18n";

type UpdateState =
  | { kind: "off" }
  | { kind: "checking" }
  | { kind: "current" }
  | { kind: "available"; info: UpdateInfo }
  | { kind: "installing"; info: UpdateInfo; progress: number | null }
  | { kind: "installFailed"; info: UpdateInfo }
  | { kind: "error" };

const toUpdateState = (found: UpdateInfo | null): UpdateState =>
  found ? { kind: "available", info: found } : { kind: "current" };

/** An update is waiting for the user: the banner and the badge show. */
const pendingUpdate = (state: UpdateState): UpdateInfo | null =>
  state.kind === "available" || state.kind === "installing" || state.kind === "installFailed"
    ? state.info
    : null;

interface ProgressEvent {
  downloaded: number;
  total: number | null;
}

/** Coalesce input without postponing the preview until a slider stops moving. */
const SAVE_INTERVAL_MS = 32;
/** How long the reset button stays armed after the first click. */
const RESET_CONFIRM_MS = 4000;

export function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [autostart, setAutostartState] = useState(false);
  const [windowsPreferences, setWindowsPreferences] = useState<WindowsPreferences | null>(null);
  // Keep the animation notice from flashing while the initial system read is pending.
  const animations = windowsPreferences?.animations ?? true;
  const [section, setSection] = useState<SectionId>("dock");
  const [weatherTarget, setWeatherTarget] = useState(0);
  const [failed, setFailed] = useState<string | null>(null);
  const [version, setVersion] = useState("");
  const [updateState, setUpdateState] = useState<UpdateState>({ kind: "checking" });
  const [confirmingReset, setConfirmingReset] = useState(false);
  const [diagnosticsState, setDiagnosticsState] = useState<"" | "copied" | "error">("");
  const [importOpen, setImportOpen] = useState(false);
  const [importText, setImportText] = useState("");
  const [importState, setImportState] = useState<"" | "done" | "empty" | "invalid" | "error">("");
  const [wallpaper, setWallpaper] = useState<string | null>(null);
  const wallpaperRevision = useRef(0);
  /** "Later" hides the banner until Settings is opened again. */
  const [bannerDismissed, setBannerDismissed] = useState(false);
  const [winIsland, setWinIsland] = useState<WinIslandSettings | null>(null);
  const pending = useRef<Partial<Config> | null>(null);
  const pendingMascotPreview = useRef(false);
  const writes = useRef(Promise.resolve(true));
  const timer = useRef<number | undefined>(undefined);
  const resetTimer = useRef<number | undefined>(undefined);

  const flushSettings = useCallback(() => {
    window.clearTimeout(timer.current);
    timer.current = undefined;
    if (pending.current) {
      writes.current = writes.current.then(async () => {
        // Take the patch when its turn starts. A failed earlier write can then
        // rejoin the queue without overwriting a newer choice for the same key.
        const latest = pending.current;
        if (!latest) return true;
        pending.current = null;
        const previewMascot = pendingMascotPreview.current;
        pendingMascotPreview.current = false;
        try {
          await saveConfig(latest, previewMascot);
          setFailed(null);
          return true;
        } catch (error) {
          const newerMascotChoice = pending.current && "mascotCharacter" in pending.current;
          pending.current = Object.assign({}, latest, pending.current);
          if (!newerMascotChoice) pendingMascotPreview.current ||= previewMascot;
          setFailed(String(error));
          return false;
        }
      });
    }
    return writes.current;
  }, []);

  useEffect(() => {
    let alive = true;
    let focusRead = 0;
    const readWindowsPreferences = () => {
      loadWindowsPreferences()
        .then((values) => { if (alive) setWindowsPreferences(values); })
        .catch(logError("Windows preferences"));
    };
    const refreshOnFocus = async () => {
      const read = ++focusRead;
      readWindowsPreferences();
      const queued = flushSettings();
      if (!await queued || !alive || pending.current || writes.current !== queued) return;
      const loaded = await loadConfig();
      // A dock menu may have hidden an item. Never replace a newer local edit
      // or a newer focus read with an older snapshot from the native bridge.
      if (alive && read === focusRead && !pending.current && writes.current === queued) {
        setConfig(loaded);
      }
    };
    const refreshWallpaper = () => {
      const read = ++wallpaperRevision.current;
      loadWallpaperPreview().then((image) => {
        if (alive && read === wallpaperRevision.current) setWallpaper(image);
      });
    };
    const onFocus = () => { refreshWallpaper(); readTarget(); void refreshOnFocus().catch(logError("refresh on focus")); };
    readWindowsPreferences();
    refreshWallpaper();
    window.addEventListener("focus", onFocus);
    Promise.all([loadConfig(), getAutostart(), loadWinIslandSettings()])
      .then(([loaded, starts, loadedIsland]) => {
        if (!alive) return;
        setConfig(loaded);
        setAutostartState(starts);
        setWinIsland(loadedIsland);
        // The only network access in Muelle, and the user can turn it off.
        if (!loaded.checkUpdates) {
          setUpdateState({ kind: "off" });
          return;
        }
        checkUpdate()
          .then((found) => alive && setUpdateState(toUpdateState(found)))
          .catch(() => alive && setUpdateState({ kind: "error" }));
      })
      .catch((error) => alive && setFailed(String(error)));
    // The search window's "settings" result opens this app at its page, and
    // the island's menu at the Island page.
    const openSection = (wanted: string | null) => {
      if (alive && (wanted === "search" || wanted === "island")) setSection(wanted);
    };
    initialSection().then(openSection).catch(() => { });
    const shown = listen<string>("show-section", ({ payload }) => openSection(payload));
    getVersion()
      .then((current) => alive && setVersion(current))
      .catch(logError("version"));
    const progress = listen<ProgressEvent>("update-progress", ({ payload }) => {
      const share = payload.total ? Math.min(payload.downloaded / payload.total, 1) : null;
      setUpdateState((state) => (state.kind === "installing" ? { ...state, progress: share } : state));
    });
    const readTarget = () => {
      void takeSettingsTarget().then((target) => {
        if (alive && target === "weather") {
          setSection("dock");
          setWeatherTarget((current) => current + 1);
        }
      }).catch(logError("settings target"));
    };
    // Subscribe before consuming the initial target; the native one-shot state
    // retains requests made before this webview finished loading.
    const navigation = listen("settings-navigation", readTarget).then((unlisten) => {
      if (alive) readTarget();
      return unlisten;
    }).catch(() => {
      if (alive) readTarget();
      return () => { };
    });
    let closing = false;
    const close = getCurrentWindow().onCloseRequested(async (event) => {
      if (!alive || closing) {
        event.preventDefault();
        return;
      }
      closing = true;
      // A change can be buffered or queued while an earlier write finishes.
      let drained: Promise<boolean>;
      do {
        drained = flushSettings();
        if (!await drained) {
          event.preventDefault();
          closing = false;
          return;
        }
      } while (pending.current || writes.current !== drained);
    });
    return () => {
      alive = false;
      window.removeEventListener("focus", onFocus);
      window.clearTimeout(timer.current);
      window.clearTimeout(resetTimer.current);
      progress.then((unlisten) => unlisten()).catch(() => { });
      shown.then((unlisten) => unlisten()).catch(() => { });
      navigation.then((unlisten) => unlisten()).catch(() => { });
      close.then((unlisten) => unlisten()).catch(() => { });
    };
  }, [flushSettings]);

  useEffect(() => {
    if (config && section === "dock" && weatherTarget) {
      const target = document.getElementById("weather-settings");
      if (target) {
        target.scrollIntoView({ block: "start" });
        setWeatherTarget(0);
      }
    }
  }, [!!config, section, weatherTarget]);

  // Shows the change at once and saves the latest value shortly after, so a
  // slider drag does not write the file on every pixel.
  const update = useCallback((patch: Partial<Config>, previewMascot = false) => {
    setConfig((current) => {
      if (!current) return current;
      const next = { ...current, ...patch };
      if (next.magnifiedSize < next.iconSize) next.magnifiedSize = next.iconSize;
      return next;
    });
    pending.current = { ...pending.current, ...patch };
    if ("mascotCharacter" in patch) pendingMascotPreview.current = previewMascot;
    if (timer.current === undefined) {
      timer.current = window.setTimeout(() => void flushSettings(), SAVE_INTERVAL_MS);
    }
  }, [flushSettings]);

  const changeAutostart = useCallback((enabled: boolean) => {
    setAutostartState(enabled);
    setAutostart(enabled).catch((error) => {
      setAutostartState(!enabled);
      setFailed(String(error));
    });
  }, []);

  const recheck = useCallback(() => {
    setUpdateState({ kind: "checking" });
    checkUpdate()
      .then((found) => setUpdateState(toUpdateState(found)))
      .catch(() => setUpdateState({ kind: "error" }));
  }, []);

  const install = useCallback((info: UpdateInfo) => {
    setUpdateState({ kind: "installing", info, progress: null });
    // On success the installer replaces this app and this process exits.
    installUpdate().catch(() => setUpdateState({ kind: "installFailed", info }));
  }, []);

  const showNotes = useCallback((info: UpdateInfo) => {
    if (info.notes) openReleaseNotes(info.notes).catch(logError("release notes"));
  }, []);

  // Built by the backend with the location and user name removed; the user
  // decides where to paste it.
  const copyDiagnostics = useCallback(() => {
    diagnostics()
      .then((text) => navigator.clipboard.writeText(text))
      .then(() => setDiagnosticsState("copied"))
      .catch((error) => {
        logError("diagnostics")(error);
        setDiagnosticsState("error");
      });
  }, []);

  // Saves any change still waiting first, so it cannot overwrite what was
  // imported a moment later.
  const runImport = useCallback(() => {
    void flushSettings()
      .then(() => importSettings(importText))
      .then((imported) => {
        setConfig(imported);
        setImportText("");
        setImportOpen(false);
        setImportState("done");
      })
      .catch((error) => {
        const code = String(error);
        setImportState(code === "empty" || code === "invalid" ? code : "error");
        if (code !== "empty" && code !== "invalid") logError("import settings")(error);
      });
  }, [flushSettings, importText]);

  const updateWinIsland = useCallback((patch: Partial<WinIslandSettings>) => {
    setWinIsland((prev) => {
      if (!prev) return prev;
      const next = { ...prev, ...patch };
      void saveWinIslandSettings(next).catch(logError("save winisland settings"));
      return next;
    });
  }, []);

  // Two clicks: the first arms the button, the second resets. Pinned and
  // recent apps stay; they belong to the user, not to the settings.
  const reset = useCallback(() => {
    if (!confirmingReset) {
      setConfirmingReset(true);
      resetTimer.current = window.setTimeout(() => setConfirmingReset(false), RESET_CONFIRM_MS);
      return;
    }
    window.clearTimeout(resetTimer.current);
    setConfirmingReset(false);
    defaultConfig()
      .then(({ pinned: _pinned, recent: _recent, shortcutsFolder: _folder, ...defaults }) =>
        // The folders and keywords the user added are theirs, too.
        update(config?.search ? {
          ...defaults,
          search: {
            ...defaults.search,
            folders: config.search.folders,
            excludedFolders: config.search.excludedFolders,
            keywords: config.search.keywords,
          },
        } : defaults),
      )
      .catch((error) => setFailed(String(error)));
  }, [confirmingReset, update]);

  const [iconPreview, setIconPreview] = useState<string | null>(null);
  const [iconProblem, setIconProblem] = useState<IconProblem | null>(null);
  const iconFile = config?.menuBarIconFile;
  useEffect(() => {
    let alive = true;
    setIconPreview(null);
    if (iconFile) {
      menuIconPreview(iconFile)
        .then((picture) => { if (alive) setIconPreview(picture); })
        .catch(() => { });
    }
    return () => { alive = false; };
  }, [iconFile]);

  const appearance = config?.appearance ?? "auto";
  useEffect(() => {
    getCurrentWindow().setTheme(windowTheme(appearance)).catch(logError("window theme"));
  }, [appearance]);

  if (!config) return <div className="window" />;
  const language = resolveLanguage(config.language, config.language === "auto" ? navigator.language : "");
  const t = textsFor(language);
  const durationFormat = new Intl.NumberFormat(config.language === "auto" ? navigator.language : config.language);
  const chooseFolder = () => {
    pickFolder(config.shortcutsFolder)
      .then((folder) => folder && update({ shortcutsFolder: folder }))
      .catch((error) => setFailed(String(error)));
  };
  const chooseClockTarget = () => {
    pickClockTarget(config.menuBarClockTarget ?? null, t.clockTargetApps, t.clockTargetAllFiles)
      .then((target) => target && update({ menuBarClockTarget: target }))
      .catch((error) => setFailed(String(error)));
  };
  const chooseMusicFolder = () => {
    pickFolder(config.menuBarMusicFolder ?? null)
      .then((folder) => folder && update({ menuBarMusicFolder: folder }))
      .catch((error) => setFailed(String(error)));
  };
  const chooseMenuIcon = () => {
    pickMenuIcon(config.menuBarIconFile ?? null, t.menuBarIconImages)
      .then((file) => {
        setIconProblem(null);
        if (file) update({ menuBarIconFile: file });
      })
      .catch((code) => setIconProblem(ICON_PROBLEMS.find((problem) => problem === code) ?? "save"));
  };
  const menuIcon = config.menuBarIcon ?? "windows";
  const iconShown = config.menuBarCircle ?? true;
  const ownMenuBarTheme = config.menuBarAppearance != null;
  // The island needs the menu bar and something to put in it.
  const islandAvailable = config.menuBar && (config.menuBarMusic || config.aiUsage);
  const islandShown = islandAvailable && (config.menuBarIsland ?? true);
  // Unless one was chosen, each style keeps its own place.
  const islandPosition = config.menuBarIslandPosition && config.menuBarIslandPosition !== "auto"
    ? config.menuBarIslandPosition
    : config.menuBarIslandStyle === "bubble" ? "right" : "center";
  // Separate from the island, the AI usage shows even while the island is hidden.
  const usageAvailable = config.menuBar && config.aiUsage;
  const usageSeparate = usageAvailable && (config.menuBarUsageSeparate ?? false);
  const usagePosition = config.menuBarUsagePosition && config.menuBarUsagePosition !== "auto"
    ? config.menuBarUsagePosition
    : "right";
  const usageGrouping = config.menuBarUsageGrouping ?? "together";
  // The border needs a capsule per AI. Elsewhere the classic design stands in
  // for it, and the saved choice stays as it was.
  const borderOffered = usageSeparate && usageGrouping === "capsules";
  const savedGauge = config.menuBarUsageGauge ?? "classic";
  const usageGauge = savedGauge === "border" && !borderOffered ? "classic" : savedGauge;
  const gaugeChoices: readonly UsageGauge[] = borderOffered ? ["classic", "ring", "border"] : ["classic", "ring"];
  const usageShown = usageAvailable && (usageSeparate || islandShown);
  const usageInNotch = !usageSeparate && config.menuBarIslandStyle !== "bubble";
  const usageManualSpacing = config.menuBarUsageManualSpacing ?? false;
  const playerShown = islandShown && config.menuBarMusic;
  const displays = windowsPreferences?.displays ?? [];
  const selectedDisplay = displays.find((display) => display.id.toLowerCase() === config.dockMonitor?.toLowerCase());
  const allDisplaysValue = "__all_displays__";
  const tileColorCount = Object.keys(config.iconTileColors ?? {}).length;
  const monitorChoices = [
    { value: "", label: t.dockMonitorAutomatic },
    { value: allDisplaysValue, label: t.dockMonitorAll },
    ...displays.map((display, index) => ({
      value: display.id,
      label: `${index + 1} · ${display.name} · ${display.width} × ${display.height}${display.primary ? ` · ${t.dockMonitorPrimary}` : ""}`,
    })),
  ];
  if (config.dockMonitor && !selectedDisplay) {
    monitorChoices.push({ value: config.dockMonitor, label: t.dockMonitorDisconnected });
  }
  const themeChoices = THEMES.map((theme) => ({
    value: theme,
    label: themeName(t, theme),
    preview: <ThemePreview appearance={theme} wallpaper={wallpaper} />,
  }));
  const appWindow = getCurrentWindow();
  const waiting = pendingUpdate(updateState);
  // An update the user asked for keeps its banner even after "Later".
  const showBanner =
    waiting !== null && (!bannerDismissed || updateState.kind !== "available");

  return (
    <div className="window" lang={language} dir={language === "ar" ? "rtl" : "ltr"}>
      <aside className="sidebar" data-tauri-drag-region>
        <div className="traffic">
          <button
            type="button"
            className="light light-close"
            aria-label={t.close}
            onClick={() => appWindow.close()}
          >
            <svg viewBox="0 0 12 12" className="light-icon" aria-hidden="true">
              <path
                d="M 3.5 3.5 L 8.5 8.5 M 8.5 3.5 L 3.5 8.5"
                stroke="#4c0002"
                strokeWidth="1.2"
                strokeLinecap="round"
              />
            </svg>
          </button>
          <button
            type="button"
            className="light light-minimize"
            aria-label={t.minimize}
            onClick={() => appWindow.minimize()}
          >
            <svg viewBox="0 0 12 12" className="light-icon" aria-hidden="true">
              <path
                d="M 2.5 6 L 9.5 6"
                stroke="#995700"
                strokeWidth="1.3"
                strokeLinecap="round"
              />
            </svg>
          </button>
          <button
            type="button"
            className="light light-zoom"
            aria-label={t.zoom}
            onClick={() => appWindow.toggleMaximize()}
          >
            <svg viewBox="0 0 12 12" className="light-icon" aria-hidden="true">
              <path
                d="M 9.5 2.5 L 9.5 6.5 L 5.5 2.5 Z M 2.5 9.5 L 2.5 5.5 L 6.5 9.5 Z"
                fill="#006500"
              />
            </svg>
          </button>
        </div>
        <nav>
          {SECTIONS.map((id) => (
            <NavItem
              key={id}
              section={id}
              active={section === id}
              onSelect={() => setSection(id)}
              badge={id === "system" && waiting ? t.updateBadge : undefined}
            >
              {sectionTitle(t, id)}
            </NavItem>
          ))}
        </nav>
        <footer className="sidebar-footer">
          <div className="sidebar-version"><span>timphop</span><span>{version ? `v${version}` : ""}</span></div>
        </footer>
      </aside>

      <main className="content">
        <header className="content-title" data-tauri-drag-region>
          {sectionTitle(t, section)}
        </header>
        {showBanner && waiting ? (
          <UpdateBanner
            t={t}
            info={waiting}
            progress={updateState.kind === "installing" ? updateState.progress : null}
            installing={updateState.kind === "installing"}
            failed={updateState.kind === "installFailed"}
            onInstall={() => install(waiting)}
            onLater={() => setBannerDismissed(true)}
            onNotes={() => showNotes(waiting)}
          />
        ) : null}
        <div className="content-body" key={section}>
          {section === "appearance" ? (
            <>
              <Card>
                <VisualChoices<Appearance>
                  label={ownMenuBarTheme ? t.themeDock : t.theme}
                  columns={4}
                  value={config.appearance ?? "auto"}
                  options={themeChoices}
                  onChange={(appearance) => update({ appearance })}
                />
                <p className="card-note row-hint">{ownMenuBarTheme ? t.themeDockHint : t.themeHint}</p>
                <Row icon={<SettingIcon name="menu" />} label={t.menuBarThemeSame} hint={t.menuBarThemeSameHint}>
                  <Toggle
                    label={t.menuBarThemeSame}
                    checked={!ownMenuBarTheme}
                    // Turning it off starts from the dock's theme, so nothing
                    // changes on screen until another theme is chosen.
                    onChange={(same) => update({ menuBarAppearance: same ? null : config.appearance ?? "auto" })}
                  />
                </Row>
                <SubRow label={t.menuBarTheme} stacked open={ownMenuBarTheme}>
                  <VisualChoices<Appearance>
                    label={t.menuBarTheme}
                    hideLabel
                    columns={3}
                    value={config.menuBarAppearance ?? config.appearance ?? "auto"}
                    options={themeChoices}
                    onChange={(menuBarAppearance) => update({ menuBarAppearance })}
                  />
                </SubRow>
                {config.menuBar ? (
                  <Row icon={<SettingIcon name="menu" />} label={t.menuBarWindowTint} hint={t.menuBarWindowTintHint}>
                    <Toggle
                      label={t.menuBarWindowTint}
                      checked={config.menuBarWindowTint ?? false}
                      onChange={(menuBarWindowTint) => update({ menuBarWindowTint })}
                    />
                  </Row>
                ) : null}
              </Card>
              <WallpaperGallery texts={t} onApplied={(image) => {
                wallpaperRevision.current += 1;
                setWallpaper(image);
              }} />
            </>
          ) : section === "dock" ? (
            <>
              <Card title={t.groupAppearance}>
                <VisualChoices<DockPosition>
                  label={t.dockPosition}
                  value={config.dockPosition}
                  options={[
                    { value: "left", label: t.dockPositionLeft, preview: <DockPreview position="left" iconSize={config.iconSize} wallpaper={wallpaper} /> },
                    { value: "bottom", label: t.dockPositionBottom, preview: <DockPreview position="bottom" iconSize={config.iconSize} wallpaper={wallpaper} /> },
                    { value: "right", label: t.dockPositionRight, preview: <DockPreview position="right" iconSize={config.iconSize} wallpaper={wallpaper} /> },
                  ]}
                  onChange={(dockPosition) => update({ dockPosition })}
                />
                <SubRow
                  label={t.dockPositionByDisplay}
                  hint={t.dockPositionByDisplayHint}
                  stacked
                  open={Boolean(config.dockAllDisplays && displays.length > 1)}
                >
                  <div className="display-positions">
                    {displays.map((display, index) => {
                      const title = `${index + 1} · ${display.name}`;
                      const meta = `${display.width} × ${display.height}${display.primary ? ` · ${t.dockMonitorPrimary}` : ""}`;
                      return (
                        <div className="display-position-row" key={display.id}>
                          <div className="display-position-info">
                            <span className="display-position-name">{title}</span>
                            <span className="display-position-meta">{meta}</span>
                          </div>
                          <Segmented<DisplayPositionChoice>
                            label={`${t.dockPositionByDisplay}: ${title}`}
                            value={displayPositionOf(config.dockPositionByDisplay, display.id)}
                            options={[
                              { value: "default", label: t.dockPositionDefault },
                              { value: "left", label: t.dockPositionLeft },
                              { value: "bottom", label: t.dockPositionBottom },
                              { value: "right", label: t.dockPositionRight },
                            ]}
                            onChange={(choice) => update({
                              dockPositionByDisplay: withDisplayPosition(
                                config.dockPositionByDisplay,
                                display.id,
                                choice,
                              ),
                            })}
                          />
                        </div>
                      );
                    })}
                  </div>
                </SubRow>
                <Row label={t.dockMonitor}>
                  <Select label={t.dockMonitor} value={config.dockAllDisplays ? allDisplaysValue : selectedDisplay?.id ?? config.dockMonitor ?? ""}
                    options={monitorChoices} onChange={(dockMonitor) => update(dockMonitor === allDisplaysValue
                      ? { dockAllDisplays: true }
                      : { dockAllDisplays: false, dockMonitor: dockMonitor || null })} />
                </Row>
                {(displays.length !== 1 || config.dockApps === "display") && (
                  <Row label={t.dockApps} hint={t.dockAppsHint}>
                    <Select<DockApps> label={t.dockApps} value={config.dockApps ?? "all"}
                      options={[{ value: "all", label: t.dockAppsAll }, { value: "display", label: t.dockAppsDisplay }]}
                      onChange={(dockApps) => update({ dockApps })} />
                  </Row>
                )}
                <Row label={t.dockEdgeGap}>
                  <Slider label={t.dockEdgeGap} value={config.dockEdgeGap ?? 8}
                    min={DOCK_EDGE_GAP.min} max={DOCK_EDGE_GAP.max}
                    onChange={(dockEdgeGap) => update({ dockEdgeGap })} />
                </Row>
                <Row label={t.size}>
                  <Slider
                    label={t.size}
                    value={config.iconSize}
                    min={ICON_SIZE.min}
                    max={ICON_SIZE.max}
                    onChange={(iconSize) => update({ iconSize })}
                  />
                </Row>
                <VisualChoices<DockDensity>
                  label={t.dockDensity}
                  value={config.dockDensity ?? "normal"}
                  options={[
                    { value: "compact", label: t.dockDensityCompact, preview: <DockDensityPreview density="compact" /> },
                    { value: "normal", label: t.dockDensityNormal, preview: <DockDensityPreview density="normal" /> },
                    { value: "spacious", label: t.dockDensitySpacious, preview: <DockDensityPreview density="spacious" /> },
                  ]}
                  onChange={(dockDensity) => update({ dockDensity })}
                />
                <VisualChoices<IconStyle>
                  label={t.iconStyle}
                  columns={2}
                  value={config.iconTiles ? config.iconTileStyle ?? "light" : "original"}
                  options={(
                    [
                      ["original", t.iconStyleOriginal, undefined],
                      ["light", t.iconStyleLight, t.iconStyleLightHint],
                      ["dark", t.iconStyleDark, undefined],
                      ["tinted", t.iconStyleTinted, undefined],
                    ] as const
                  ).map(([value, label, hint]) => ({ value, label, hint, preview: <IconStylePreview style={value} tint={config.iconTint ?? ""} /> }))}
                  onChange={(style) => update(style === "original" ? { iconTiles: false } : { iconTiles: true, iconTileStyle: style })}
                />
                <SubRow label={t.iconTint} open={Boolean(config.iconTiles) && config.iconTileStyle === "tinted"}>
                  <TintSwatches
                    value={config.iconTint ?? ""}
                    auto={t.iconTintAuto}
                    custom={t.iconTintCustom}
                    onChange={(iconTint) => update({ iconTint })}
                  />
                </SubRow>
                <SubRow label={t.iconTileColors} hint={t.iconTileColorsHint} open={Boolean(config.iconTiles)}>
                  {tileColorCount > 0 ? (
                    <button type="button" className="push" onClick={() => update({ iconTileColors: {} })}>
                      {t.iconTileColorsReset.replace("{count}", String(tileColorCount))}
                    </button>
                  ) : null}
                </SubRow>
                <Row icon={<SettingIcon name="magnification" />} label={t.magnification} hint={t.magnificationHint}>
                  <Toggle
                    label={t.magnification}
                    checked={config.magnification}
                    onChange={(magnification) => update({ magnification })}
                  />
                </Row>
                <SubRow label={t.magnifiedSize} open={config.magnification}>
                  <Slider
                    label={t.magnifiedSize}
                    value={config.magnifiedSize}
                    min={config.iconSize}
                    max={MAX_MAGNIFIED_SIZE}
                    onChange={(magnifiedSize) => update({ magnifiedSize })}
                  />
                </SubRow>
              </Card>
              <Card title={t.groupBehavior}>
                <VisualChoices<DockHidingMode>
                  label={t.dockHidingMode}
                  value={config.autoHide ? "automatic" : config.smartHide ? "intelligent" : "visible"}
                  options={[
                    { value: "visible", label: t.dockHidingVisible, hint: t.dockHidingVisibleHint, preview: <HidingPreview mode="visible" target="dock" wallpaper={wallpaper} /> },
                    { value: "automatic", label: t.dockHidingAutomatic, hint: t.dockHidingAutomaticHint, preview: <HidingPreview mode="automatic" target="dock" wallpaper={wallpaper} /> },
                    { value: "intelligent", label: t.dockHidingIntelligent, hint: t.dockHidingIntelligentHint, preview: <HidingPreview mode="intelligent" target="dock" wallpaper={wallpaper} /> },
                  ]}
                  onChange={(mode) => update({ autoHide: mode === "automatic", smartHide: mode === "intelligent" })}
                />
                <SubRow label={t.dockWindowGap} open={!config.autoHide && !(config.smartHide ?? false)}>
                  <Slider
                    label={t.dockWindowGap}
                    value={config.dockWindowGap ?? 8}
                    min={DOCK_WINDOW_GAP.min}
                    max={DOCK_WINDOW_GAP.max}
                    onChange={(dockWindowGap) => update({ dockWindowGap })}
                  />
                </SubRow>
                <SubRow label={t.dockAutoHideSpeed} open={config.autoHide || (config.smartHide ?? false)}>
                  <Segmented<DockAutoHideSpeed>
                    label={t.dockAutoHideSpeed}
                    value={config.dockAutoHideSpeed ?? "fast"}
                    options={[
                      { value: "smooth", label: t.dockAutoHideSmooth },
                      { value: "normal", label: t.dockDensityNormal },
                      { value: "fast", label: t.genieSpeedFast },
                    ]}
                    onChange={(dockAutoHideSpeed) => update({ dockAutoHideSpeed })}
                  />
                </SubRow>
                <Row icon={<SettingIcon name="bounce" />} label={t.bounceOnOpen}>
                  <Toggle
                    label={t.bounceOnOpen}
                    checked={config.bounceOnOpen}
                    onChange={(bounceOnOpen) => update({ bounceOnOpen })}
                  />
                </Row>
                <Row icon={<SettingIcon name="mascot" />} label={t.mascot} hint={t.mascotHint}>
                  <Toggle
                    label={t.mascot}
                    checked={config.mascot}
                    onChange={(mascot) => update({ mascot })}
                  />
                </Row>
                <SubRow label={t.mascotCharacter} stacked open={config.mascot}>
                  <VisualChoices<MascotCharacter>
                    label={t.mascotCharacter}
                    hideLabel
                    columns={3}
                    value={config.mascotCharacter ?? "santa"}
                    options={[
                      { value: "santa", label: t.mascotSanta, preview: <MascotPreview character="santa" enabled={animations && config.mascot} /> },
                      { value: "crab", label: t.mascotCrab, preview: <MascotPreview character="crab" enabled={animations && config.mascot} /> },
                      { value: "cat", label: t.mascotCat, preview: <MascotPreview character="cat" enabled={animations && config.mascot} /> },
                      { value: "fox", label: t.mascotFox, preview: <MascotPreview character="fox" enabled={animations && config.mascot} /> },
                      { value: "capybara", label: t.mascotCapybara, preview: <MascotPreview character="capybara" enabled={animations && config.mascot} /> },
                      { value: "mochi", label: t.mascotMochi, preview: <MascotPreview character="mochi" enabled={animations && config.mascot} /> },
                      { value: "girl", label: t.mascotGirl, preview: <MascotPreview character="girl" enabled={animations && config.mascot} /> },
                    ]}
                    onChange={(mascotCharacter) => update({ mascotCharacter }, true)}
                    onReselect={(mascotCharacter) => update({ mascotCharacter }, true)}
                  />
                </SubRow>
                <SubRow label={t.mascotAlwaysVisible} hint={t.mascotAlwaysVisibleHint} open={config.mascot}>
                  <Toggle
                    label={t.mascotAlwaysVisible}
                    checked={config.mascotAlwaysVisible ?? true}
                    onChange={(mascotAlwaysVisible) => update({ mascotAlwaysVisible })}
                  />
                </SubRow>
                <SubRow label={t.mascotBreak} hint={t.mascotBreakHint} open={config.mascot}>
                  <Toggle
                    label={t.mascotBreak}
                    checked={config.mascotBreakReminder ?? false}
                    onChange={(mascotBreakReminder) => update({ mascotBreakReminder })}
                  />
                </SubRow>
                <Row icon={<SettingIcon name="indicators" />} label={t.showIndicators}>
                  <Toggle
                    label={t.showIndicators}
                    checked={config.showIndicators}
                    onChange={(showIndicators) => update({ showIndicators })}
                  />
                </Row>
                <Row icon={<SettingIcon name="recents" />} label={t.showRecents} hint={t.showRecentsHint}>
                  <Toggle
                    label={t.showRecents}
                    checked={config.showRecents}
                    onChange={(showRecents) => update({ showRecents })}
                  />
                </Row>
                <Row icon={<SettingIcon name="divider" />} label={t.separatePinned} hint={t.separatePinnedHint}>
                  <Toggle
                    label={t.separatePinned}
                    checked={config.separatePinned ?? true}
                    onChange={(separatePinned) => update({ separatePinned })}
                  />
                </Row>
                <Row icon={<SettingIcon name="jumpList" />} label={t.jumpLists} hint={t.jumpListsHint}>
                  <Toggle
                    label={t.jumpLists}
                    checked={config.jumpLists}
                    onChange={(jumpLists) => update({ jumpLists })}
                  />
                </Row>
              </Card>
              <div id="weather-settings">
                <WeatherSettings config={config} texts={t} onChange={update} />
              </div>
              <Card>
                <DockClockPreview
                  on={config.dockClock ?? false}
                  weather={config.weather ?? true}
                  order={dockWidgets(config.dockWidgetOrder)}
                  locale={config.language === "auto" ? navigator.language : config.language}
                  wallpaper={wallpaper}
                />
                <Row label={t.dockClock} hint={t.dockClockHint}>
                  <Toggle
                    label={t.dockClock}
                    checked={config.dockClock ?? false}
                    onChange={(dockClock) => update({ dockClock })}
                  />
                </Row>
              </Card>
              <Card>
                <FeatureTiles
                  label={t.dockItems}
                  columns={4}
                >
                  <FeatureTile key="start" label={t.showStart} preview={<DockItemPreview item="start" />} checked={config.showStart ?? true} onChange={(showStart) => update({ showStart })} />
                  <FeatureTile key="explorer" label={t.pinExplorer} hint={t.pinExplorerHint} preview={<DockItemPreview item="explorer" />} checked={config.pinExplorer ?? true} onChange={(pinExplorer) => update({ pinExplorer })} />
                  <FeatureTile key="downloads" label={t.showDownloads} preview={<DockItemPreview item="downloads" />} checked={config.showDownloads ?? true} onChange={(showDownloads) => update({ showDownloads })} />
                  <FeatureTile key="trash" label={t.showTrash} preview={<DockItemPreview item="trash" />} checked={config.showTrash ?? true} onChange={(showTrash) => update({ showTrash })} />
                </FeatureTiles>
              </Card>
              <Card>
                <Row icon={<SettingIcon name="folder" />} label={t.shortcutsFolder} hint={config.shortcutsFolder ?? t.shortcutsFolderHint}>
                  <div className="push-group">
                    {config.shortcutsFolder ? (
                      <button type="button" className="push" onClick={() => update({ shortcutsFolder: null })}>
                        {t.shortcutsFolderRemove}
                      </button>
                    ) : null}
                    <button type="button" className="push" onClick={chooseFolder}>
                      {t.shortcutsFolderChoose}
                    </button>
                  </div>
                </Row>
              </Card>
            </>
          ) : section === "windows" ? (
            <>
              <Card title={t.groupMinimize}>
                <Row icon={<SettingIcon name="genie" />} label={t.genie} hint={t.genieHint}>
                  <Toggle
                    label={t.genie}
     review: <SpeedPreview speed="faster" />, detail: `${durationFormat.format(0.25)} s` },
                    ]}
                    onChange={(genieSpeed) => update({ genieSpeed })}
                  />
                </SubRow>
                <SubRow label={t.genieOff} hint={t.genieOffHint} open={config.genie && !animations}>
                  <button type="button" className="push" onClick={() => void openAnimationSettings()}>
                    {t.genieOffAction}
                  </button>
                </SubRow>
                <Row icon={<SettingIcon name="windows" />} label={t.showMinimized} hint={t.showMinimizedHint}>
                  <Toggle
                    label={t.showMinimized}
                    checked={config.showMinimized}
                    onChange={(showMinimized) => update({ showMinimized })}
                  />
                </Row>
              </Card>
              <Card title={t.windowPreviews}>
                <VisualChoices<WindowPreviews>
                  label