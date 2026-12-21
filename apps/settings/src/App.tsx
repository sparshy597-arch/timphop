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
