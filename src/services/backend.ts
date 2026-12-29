import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { emitTo, listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';

// These types mirror devices, profiles, overlay and system in src-tauri/src.

export type Rgb = [number, number, number];

export type IntegrationState =
  'connected' | 'disconnected' | 'needsAccess' | 'error';

export interface Integration {
  id: string;
  name: string;
  state: IntegrationState;
  message: string | null;
}

export type DeviceKind =
  'motherboard' | 'memory' | 'gpu' | 'cooler' | 'keyboard' | 'mouse' | 'other';

/** An effect a device offers, and which settings change it. */
export interface EffectInfo {
  effect: string;
  name: string;
  hasColor: boolean;
  hasSpeed: boolean;
  hasBrightness: boolean;
  /** Only runs while this app does, and in visible steps. */
  drawnByApp: boolean;
}

export interface ActiveEffect {
  effect: string;
  name: string;
  /** Null if the effect chooses its own colors. */
  color: Rgb | null;
  /** Percent. */
  speed: number;
}

export interface Device {
  /** Unique within its integration. */
  id: string;
  integrationId: string;
  name: string;
  vendor: string;
  kind: DeviceKind;
  activeMode: string | null;
  color: Rgb | null;
  supportsColor: boolean;
  /** Whether zones can have different colors. */
  supportsZones: boolean;
  /** Percent. */
  brightness: number;
  /** Set if the whole device shows one effect. */
  effect: ActiveEffect | null;
  /** Effects for the whole device. Zones can have others. */
  effects: EffectInfo[];
  zones: DeviceZone[];
}

export interface DeviceZone {
  /** Position in the device's zone list, used to address the zone. */
  index: number;
  name: string;
  /** Null if the device does not tell. */
  ledCount: number | null;
  /** Set if the user has to tell how many LEDs are connected. */
  maxLedCount: number | null;
  color: Rgb | null;
  /** Percent. */
  brightness: number;
  effect: ActiveEffect | null;
  effects: EffectInfo[];
}

/** A device, or one of its zones. */
export interface LightingTarget {
  integrationId: string;
  deviceId: string;
  zone: number | null;
}

export interface DeviceSnapshot {
  devices: Device[];
  integrations: Integration[];
}

export type Lighting =
  | { type: 'off' }
  | { type: 'static'; color: Rgb; brightness: number }
  | {
      type: 'effect';
      effect: string;
      color: Rgb;
      brightness: number;
      speed: number;
    };

/** A light saved in a theme. Devices are known by name. */
export interface ThemeLight {
  /** Null stands for every device. */
  device: string | null;
  /** Tells devices with the same name apart. Null stands for all of them. */
  position: number | null;
  /** Null stands for the whole device. */
  zone: string | null;
  lighting: Lighting;
}

/** Whether a device took its light while a theme is applied. */
export interface LightAnswer extends LightingTarget {
  worked: boolean;
}

export interface Profile {
  id: number;
  name: string;
  lights: ThemeLight[];
  /** The accent color it gives Windows. */
  accent: Rgb | null;
  /** Data URL of a thumbnail of the display, with the layers. */
  picture: string | null;
  hasPicture: boolean;
  animated: boolean;
  /** The fan profile it brings along. Null leaves the fans as they are. */
  fans: FanChoice | null;
}

export interface Profiles {
  profiles: Profile[];
  active: number | null;
  applyOnStart: boolean;
  display: DisplaySize;
}

export interface DisplaySize {
  width: number;
  height: number;
  /** False while the display has not been asked. */
  confirmed: boolean;
}

/** The visible area, as fractions of the picture's size. */
export interface Crop {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface CropSource {
  /** Data URL of the whole picture. */
  picture: string;
  width: number;
  height: number;
  crop: Crop | null;
  display: DisplaySize;
}

export interface Wallpaper {
  /** Name in the library, or the project of Wallpaper Engine. */
  file: string;
  /** Data URL of a thumbnail. */
  preview: string | null;
  /** Only for wallpapers of Wallpaper Engine. */
  engineTitle: string | null;
  /** Percent. Only for wallpapers of Wallpaper Engine. */
  volume: number | null;
}

export type WindowsMode = 'dark' | 'light';

/** Null leaves a setting as it is. */
export interface WindowsColors {
  accent: Rgb | null;
  mode: WindowsMode | null;
  transparency: boolean | null;
}

/** Settings of Smooth, a replacement for the taskbar. */
export interface SmoothLook {
  theme: 'dark' | 'light' | 'windows';
  accent:
    { type: 'wallpaper' } | { type: 'windows' } | { type: 'color'; color: Rgb };
  /** What can be seen through the panels. */
  glass: 'live' | 'wallpaper' | 'solid';
  /** How solid the panels are, from 30 to 95 percent. */
  tint: number;
}

/** The look of Windows. Null leaves a setting as it is. */
export interface Desktop extends WindowsColors {
  wallpaper: Wallpaper | null;
  /** Covers the wallpaper as long as Wallpaper Engine runs. */
  moving: Wallpaper | null;
  lockScreen: Wallpaper | null;
  smooth: SmoothLook | null;
}

export type WindowsScreen = 'desktop' | 'lock';

export interface EngineWallpaper {
  title: string;
  file: string;
  preview: string | null;
  kind: 'video' | 'scene' | 'web';
  /** Only for those of the Steam Workshop. */
  workshopId: string | null;
  /** Left out of the lists by the user. */
  hidden: boolean;
}

/** A picture that this app keeps a copy of. */
export interface SavedWallpaper {
  file: string;
  preview: string | null;
  width: number;
  height: number;
  /** Names of the profiles that show it. */
  usedBy: string[];
}

export type SearchSort = 'best' | 'popular' | 'newest';

export interface SearchPage<T> {
  items: T[];
  more: boolean;
}

export interface WorkshopQuery {
  text: string;
  tags: string[];
  sort: SearchSort;
  page: number;
}

export interface WorkshopWallpaper {
  id: string;
  title: string;
  preview: string | null;
  tags: string[];
  subscriptions: number;
}

export interface PictureQuery {
  text: string;
  category: string | null;
  /** A tag that all results have. */
  topic: string | null;
  /** Such as "1920x1080". */
  atLeast: string | null;
  /** Such as "16x9". */
  ratio: string | null;
  sort: SearchSort;
  page: number;
}

export interface FoundPicture {
  id: string;
  preview: string;
  resolution: string;
}

/** Percent, degrees Celsius and turns per minute. Null if it cannot be read on this PC. */
export interface Readings {
  cpuLoad: number | null;
  /** This and the fans come from the program of the motherboard, some seconds later. */
  cpuTemperature: number | null;
  memoryLoad: number | null;
  gpuLoad: number | null;
  gpuTemperature: number | null;
  gpuMemoryLoad: number | null;
  /** Of the disk Windows is on. */
  diskLoad: number | null;
  diskTemperature: number | null;
  cpuFan: number | null;
  pump: number | null;
  sysFan1: number | null;
  sysFan2: number | null;
  sysFan3: number | null;
}

/** What the readings belong to. Null if it cannot be read on this PC. */
export interface SystemInfo {
  os: string | null;
  cpu: string | null;
  memoryBytes: number;
  gpu: string | null;
  gpuMemoryBytes: number | null;
  motherboard: string | null;
  bios: string | null;
  /** One entry for each kind of module. */
  memory: MemoryModules[];
}

export interface MemoryModules {
  name: string | null;
  count: number;
  megabytesEach: number;
  /** Such as "DDR5". */
  kind: string | null;
  /** Transfers per second in millions, as it runs now. */
  speed: number | null;
}

export interface Disk {
  name: string;
  isSsd: boolean;
  bytes: number;
  /** Degrees Celsius. */
  temperature: number | null;
  /** Those with a drive letter. */
  volumes: { letter: string; bytes: number; usedBytes: number }[];
}

export type Sensor = keyof Readings;

export type LayerContent =
  | { type: 'text'; text: string }
  /** The label is shown before the value. */
  | { type: 'sensor'; sensor: Sensor; label: string };

/** Drawn over the display picture. Later layers cover earlier ones. */
export interface Layer {
  id: number;
  content: LayerContent;
  /** Where the text is anchored, as fractions of the display. */
  x: number;
  y: number;
  /** Font size as a fraction of the display's height. */
  size: number;
  color: Rgb;
  bold: boolean;
  align: 'left' | 'center' | 'right';
}

function requireTauri() {
  if (!isTauri()) {
    throw new Error(
      'The Rust backend is not running. Start the desktop app with "npm run tauri dev".',
    );
  }
}

/** This file is the only place where the frontend talks to the Rust backend. */
export async function getDeviceSnapshot(): Promise<DeviceSnapshot> {
  requireTauri();
  return invoke<DeviceSnapshot>('get_device_snapshot');
}

export interface DeviceBattery {
  integrationId: string;
  /** Percent. Null if the device does not tell. */
  level: number | null;
  charging: boolean;
  /** It has power from a cable, even if it is full. */
  pluggedIn: boolean;
}

/** Only devices with a battery whose state is known. */
export async function getBatteries(): Promise<DeviceBattery[]> {
  requireTauri();
  return invoke<DeviceBattery[]>('get_batteries');
}

export async function applyLighting(
  target: LightingTarget,
  lighting: Lighting,
): Promise<void> {
  requireTauri();
  return invoke('apply_lighting', { ...target, lighting });
}

export async function setLedCount(
  device: Device,
  zone: number,
  count: number,
): Promise<void> {
  return invoke('set_led_count', {
    integrationId: device.integrationId,
    deviceId: device.id,
    zone,
    count,
  });
}

/** Shows the administrator prompt of Windows. */
export async function setMemoryAccess(allow: boolean): Promise<void> {
  return invoke('set_memory_access', { allow });
}

export async function getProfiles(): Promise<Profiles> {
  requireTauri();
  return invoke<Profiles>('get_profiles');
}

/** Resolves to a list of problems, for example devices that are missing. */
export async function applyProfile(id: number): Promise<string[]> {
  return invoke<string[]>('apply_profile', { id });
}

export async function createProfile(name: string): Promise<void> {
  return invoke('create_profile', { name });
}

/** Replaces the profile's colors with the current lighting. */
export async function updateProfileLighting(id: number): Promise<void> {
  return invoke('update_profile_lighting', { id });
}

/** Applies only the lights of the theme. Returns a list of problems. */
export async function restoreProfileLighting(id: number): Promise<string[]> {
  return invoke<string[]>('restore_profile_lighting', { id });
}

export async function renameProfile(id: number, name: string): Promise<void> {
  return invoke('rename_profile', { id, name });
}

export async function deleteProfile(id: number): Promise<void> {
  return invoke('delete_profile', { id });
}

export async function setApplyOnStart(enabled: boolean): Promise<void> {
  return invoke('set_apply_on_start', { enabled });
}

export async function getCropSource(id: number): Promise<CropSource> {
  return invoke<CropSource>('get_crop_source', { id });
}

export async function setProfileCrop(id: number, crop: Crop): Promise<void> {
  return invoke('set_profile_crop', { id, crop });
}

export async function getProfileLayers(id: number): Promise<Layer[]> {
  return invoke<Layer[]>('get_profile_layers', { id });
}

export async function setProfileLayers(
  id: number,
  layers: Layer[],
): Promise<void> {
  return invoke('set_profile_layers', { id, layers });
}

export async function getProfileDesktop(id: number): Promise<Desktop> {
  return invoke<Desktop>('get_profile_desktop', { id });
}

/** Opens a file dialog; resolves to false if it is cancelled. */
export async function chooseProfileWallpaper(
  id: number,
  screen: WindowsScreen,
): Promise<boolean> {
  return invoke('choose_profile_wallpaper', { id, screen });
}

export async function removeProfileWallpaper(
  id: number,
  screen: WindowsScreen,
): Promise<void> {
  return invoke('remove_profile_wallpaper', { id, screen });
}

export async function copyWallpaperToLockScreen(id: number): Promise<void> {
  return invoke('use_wallpaper_on_lock_screen', { id });
}

/** Whether it is installed, running or not. */
export async function hasWallpaperEngine(): Promise<boolean> {
  return invoke<boolean>('has_wallpaper_engine');
}

/** Null if Wallpaper Engine is not running. */
export async function getEngineWallpapers(): Promise<EngineWallpaper[] | null> {
  return invoke<EngineWallpaper[] | null>('get_engine_wallpapers');
}

export async function hideEngineWallpaper(
  file: string,
  hidden: boolean,
): Promise<void> {
  return invoke('hide_engine_wallpaper', { file, hidden });
}

/** Null removes the moving wallpaper. */
export async function setEngineWallpaper(
  id: number,
  file: string | null,
): Promise<void> {
  return invoke('set_engine_wallpaper', { id, file });
}

/** Uses a picture of the wallpaper. Takes some seconds. */
export async function setEnginePicture(
  id: number,
  screen: WindowsScreen,
  file: string,
): Promise<void> {
  return invoke('set_engine_picture', { id, screen, file });
}

export async function setEngineVolume(
  id: number,
  volume: number,
): Promise<void> {
  return invoke('set_engine_volume', { id, volume });
}

export async function getSavedWallpapers(): Promise<SavedWallpaper[]> {
  return invoke<SavedWallpaper[]>('get_saved_wallpapers');
}

/** Opens a file dialog. Resolves to what went wrong. */
export async function addWallpapers(): Promise<string[]> {
  return invoke<string[]>('add_wallpapers');
}

export async function deleteWallpaper(file: string): Promise<void> {
  return invoke('delete_wallpaper', { file });
}

export async function setSavedWallpaper(
  id: number,
  screen: WindowsScreen,
  file: string,
): Promise<void> {
  return invoke('set_saved_wallpaper', { id, screen, file });
}

export async function searchWorkshop(
  query: WorkshopQuery,
): Promise<SearchPage<WorkshopWallpaper>> {
  return invoke('search_workshop', { query });
}

/** Files of installed Workshop wallpapers by their number. */
export async function getWorkshopFiles(): Promise<Record<string, string>> {
  return invoke('get_workshop_files');
}

export async function openInSteam(id: string): Promise<void> {
  return invoke('open_in_steam', { id });
}

export async function searchPictures(
  query: PictureQuery,
): Promise<SearchPage<FoundPicture>> {
  return invoke('search_pictures', { query });
}

/** Downloads a picture and resolves to its file in the library. */
export async function savePicture(id: string): Promise<string> {
  return invoke<string>('save_picture', { id });
}

export async function setProfileWindowsColors(
  id: number,
  colors: WindowsColors,
): Promise<void> {
  return invoke('set_profile_windows_colors', { id, colors });
}

/** How Smooth looks now. Null if it was never used on this PC. */
export async function getSmoothLook(): Promise<SmoothLook | null> {
  return invoke<SmoothLook | null>('get_smooth_look');
}

/** Only saves. Smooth has to be restarted to show the change. */
export async function setProfileSmooth(
  id: number,
  look: SmoothLook | null,
): Promise<void> {
  return invoke('set_profile_smooth', { id, look });
}

/** Restarts Smooth if it looks different now. */
export async function applyProfileSmooth(id: number): Promise<void> {
  return invoke('apply_profile_smooth', { id });
}

export async function getReadings(): Promise<Readings> {
  return invoke<Readings>('get_readings');
}

/** The disk of Windows comes first. */
export async function getDisks(): Promise<Disk[]> {
  return invoke<Disk[]>('get_disks');
}

export async function getSystemInfo(): Promise<SystemInfo> {
  return invoke<SystemInfo>('get_system_info');
}

/** Opens a file dialog. A video still has to be converted. */
export async function chooseProfilePicture(
  id: number,
): Promise<'cancelled' | 'picture' | 'video'> {
  return invoke('choose_profile_picture', { id });
}

/** The video that was just chosen. */
export async function readChosenVideo(): Promise<ArrayBuffer> {
  return invoke('read_chosen_video');
}

/** A video of Wallpaper Engine that is on this PC. */
export interface EngineVideo {
  id: string;
  title: string;
  preview: string | null;
  workshopId: string | null;
}

export async function getEngineVideos(): Promise<EngineVideo[]> {
  return invoke<EngineVideo[]>('get_engine_videos');
}

/** `readChosenVideo` reads it then. */
export async function chooseEngineVideo(id: string): Promise<void> {
  return invoke('choose_engine_video', { id });
}

/** Takes the video as an animated WebP picture. */
export async function setProfileVideo(
  id: number,
  picture: Uint8Array,
): Promise<void> {
  return invoke('set_profile_video', picture, {
    headers: { profile: String(id) },
  });
}

/** Wallpapers of the Workshop whose preview is a GIF. */
export async function searchGifs(
  query: WorkshopQuery,
): Promise<SearchPage<WorkshopWallpaper>> {
  return invoke('search_gifs', { query });
}

/** Downloads a found GIF or picture and shows it on the display. */
export async function downloadProfilePicture(
  id: number,
  site: 'workshop' | 'wallhaven',
  picture: string,
): Promise<void> {
  return invoke('download_profile_picture', { id, site, picture });
}

export async function removeProfilePicture(id: number): Promise<void> {
  return invoke('remove_profile_picture', { id });
}

export interface Autostart {
  enabled: boolean;
  /** False in the development version, which cannot start alone. */
  available: boolean;
}

export async function getAutostart(): Promise<Autostart> {
  requireTauri();
  return invoke<Autostart>('get_autostart');
}

export async function setAutostart(enabled: boolean): Promise<void> {
  return invoke('set_autostart', { enabled });
}

/** False while the app is hidden in the tray. */
export async function isWindowVisible(): Promise<boolean> {
  return !isTauri() || getCurrentWindow().isVisible();
}

export async function getAppVersion(): Promise<string> {
  requireTauri();
  return getVersion();
}

/** What is in a backup file. */
export interface BackupSummary {
  path: string;
  appVersion: string;
  profiles: string[];
  pictures: number;
  colors: number;
}

export interface Imported {
  palette: string[];
  problems: string[];
  /** Path of a backup of what was replaced. */
  previous: string;
}

/** Opens a file dialog. Resolves to the path, or null if it is cancelled. */
export async function exportBackup(palette: string[]): Promise<string | null> {
  const now = new Date();
  const date = [now.getFullYear(), now.getMonth() + 1, now.getDate()]
    .map((part) => String(part).padStart(2, '0'))
    .join('-');
  const fileName = `Unified RGB Control ${date}.zip`;
  return invoke<string | null>('export_backup', { palette, fileName });
}

/** Opens a file dialog. Resolves to null if it is cancelled. */
export async function chooseBackup(): Promise<BackupSummary | null> {
  return invoke<BackupSummary | null>('choose_backup');
}

/** `palette` is the current one, which is kept in a backup. */
export async function importBackup(
  path: string,
  palette: string[],
): Promise<Imported> {
  return invoke<Imported>('import_backup', { path, palette });
}

export type MediaKey =
  'playPause' | 'next' | 'previous' | 'volumeUp' | 'volumeDown' | 'mute';

/** Keys held together. `key` is a `KeyboardEvent.code`. */
export interface Shortcut {
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  win: boolean;
  key: string | null;
}

export type MouseAction =
  | {
      type:
        | 'factory'
        | 'nothing'
        /** A cap is in the place of this side button. */
        | 'cap'
        | 'cycleDpi'
        | 'nextDpi'
        | 'previousDpi';
    }
  /** 1 left, 2 right, 3 middle, 4 back, 5 forward. */
  | { type: 'click'; button: number }
  | { type: 'keys'; shortcut: Shortcut }
  | { type: 'media'; key: MediaKey };

export interface MouseSettings {
  levels: number[];
  level: number;
  /** For the buttons after left, right and middle. */
  buttons: MouseAction[];
}

export interface MouseView {
  connected: boolean;
  dpi: number;
  minDpi: number;
  maxDpi: number;
  storedLevels: number[];
  level: number;
  /** Indexes in `MouseSettings.buttons`. */
  pressed: number[];
  problem: string | null;
  /** Null if the app leaves the mouse alone. */
  settings: MouseSettings | null;
}

/** For a display that shows its own content instead of the picture. */
export async function reconnectDisplay(): Promise<void> {
  return invoke('reconnect_display');
}

/** Takes some seconds, and ends when the display is back. */
export async function restartDisplay(): Promise<void> {
  return invoke('restart_display');
}

export async function getMouse(): Promise<MouseView> {
  requireTauri();
  return invoke<MouseView>('get_mouse');
}

export async function setMouse(settings: MouseSettings | null): Promise<void> {
  return invoke('set_mouse', { settings });
}

export type FanChoice =
  /** "msi" stands for the curves that were set in the program of the maker, whichever it is. */
  | { type: 'msi' | 'silent' | 'balanced' | 'performance' }
  | { type: 'own'; id: number };

export interface CurvePoint {
  /** Of the processor, in degrees Celsius. */
  temperature: number;
  /** Percent. */
  speed: number;
}

/** Four points. Between them the speed changes evenly. */
export type FanCurve = CurvePoint[];

export interface Fan {
  name: string;
  minSpeed: number;
  /** Cools the processor, so it has to reach full speed in time. */
  isCritical: boolean;
  /** Where its speed is. */
  sensor: 'cpuFan' | 'pump' | 'sysFan1' | 'sysFan2' | 'sysFan3';
}

export interface FanProfile {
  choice: FanChoice;
  name: string;
  /** One for each fan. Null if the program of the maker keeps them to itself. */
  curves: FanCurve[] | null;
}

export interface FansView {
  helper: 'unsupported' | 'missing' | 'stopped' | 'outdated' | 'ready';
  /** Of the maker of the motherboard, such as MSI Center. */
  program: string;
  fans: Fan[];
  profiles: FanProfile[];
  selected: FanChoice | null;
  problem: string | null;
  /** Where critical fans have to run at full speed at the latest. */
  fullSpeedBy: number;
  maxTemperature: number;
}

export async function getFans(): Promise<FansView> {
  requireTauri();
  return invoke<FansView>('get_fans');
}

export async function selectFans(choice: FanChoice): Promise<void> {
  return invoke('select_fans', { choice });
}

/** Adds a profile if the ID is null. Resolves to the ID. */
export async function saveFanProfile(
  id: number | null,
  name: string,
  curves: FanCurve[],
): Promise<number> {
  return invoke<number>('save_fan_profile', { id, name, curves });
}

export async function deleteFanProfile(id: number): Promise<void> {
  return invoke('delete_fan_profile', { id });
}

export async function setProfileFans(
  id: number,
  choice: FanChoice | null,
): Promise<void> {
  return invoke('set_profile_fans', { id, choice });
}

/** Shows the administrator prompt of Windows. */
export async function setFanHelper(install: boolean): Promise<void> {
  return invoke('set_fan_helper', { install });
}

/** How translucent the window is. */
export interface Glass {
  /** By default as set in Windows. */
  mode: 'windows' | 'on' | 'off';
  /** Percent of the blurred background that shows through. */
  strength: number;
}

export interface WindowLook {
  /** Of Windows. */
  accent: Rgb | null;
  /** What follows from the mode. */
  transparency: boolean;
  /** Whether Windows allows it. Otherwise it blurs nothing. */
  windowsTransparency: boolean;
  glass: Glass;
}

export async function setGlass(glass: Glass): Promise<void> {
  return invoke('set_glass', { glass });
}

export async function getWindowLook(): Promise<WindowLook> {
  requireTauri();
  return invoke<WindowLook>('get_window_look');
}

/** Resolves to a function that ends it. */
export async function onLightAnswer(
  handler: (answer: LightAnswer) => void,
): Promise<() => void> {
  requireTauri();
  return listen<LightAnswer>('light-answer', ({ payload }) => handler(payload));
}

/** Resolves to a function that ends it. */
export async function onWindowLook(
  handler: (look: WindowLook) => void,
): Promise<() => void> {
  requireTauri();
  return listen<WindowLook>('window-look', ({ payload }) => handler(payload));
}

export type UpdateStatus =
  | {
      type:
        'unknown' | 'checking' | 'newest' | 'available' | 'preparing' | 'ready';
    }
  | { type: 'installing' }
  | { type: 'downloading'; percent: number | null }
  | { type: 'failed'; message: string };

export interface UpdateView {
  status: UpdateStatus;
  /** The new version, if there is one. */
  version: string | null;
  notes: string | null;
  /** The user does not want it before the next start. */
  postponed: boolean;
  /** The version before the update that was just installed. */
  updatedFrom: string | null;
}

export async function getUpdate(): Promise<UpdateView> {
  requireTauri();
  return invoke<UpdateView>('get_update');
}

export async function onUpdateChange(handler: () => void): Promise<() => void> {
  requireTauri();
  return listen('update-changed', handler);
}

export async function checkUpdate(): Promise<void> {
  requireTauri();
  await invoke('check_update');
}

/** Ends the app if it works. */
export async function installUpdate(): Promise<void> {
  requireTauri();
  await invoke('install_update');
}

/** Whether new versions are downloaded without asking. */
export async function getBackgroundUpdates(): Promise<boolean> {
  requireTauri();
  return invoke<boolean>('get_background_updates');
}

export async function setBackgroundUpdates(enabled: boolean): Promise<void> {
  requireTauri();
  await invoke('set_background_updates', { enabled });
}

export async function postponeUpdate(): Promise<void> {
  requireTauri();
  await invoke('postpone_update');
}

/** What is new is not shown again. */
export async function closeNews(): Promise<void> {
  requireTauri();
  await invoke('close_news');
}

export async function minimizeWindow(): Promise<void> {
  requireTauri();
  await getCurrentWindow().minimize();
}

export async function toggleMaximizeWindow(): Promise<void> {
  requireTauri();
  await getCurrentWindow().toggleMaximize();
}

/** The app goes on in the tray. */
export async function closeWindow(): Promise<void> {
  requireTauri();
  await getCurrentWindow().close();
}

export async function openWindowMenu(): Promise<void> {
  requireTauri();
  await invoke('open_window_menu');
}

/** Tells the state at once and whenever it changes. */
export async function onWindowState(
  handler: (state: { maximized: boolean; focused: boolean }) => void,
): Promise<() => void> {
  requireTauri();
  const current = getCurrentWindow();
  const tell = async () =>
    handler({
      maximized: await current.isMaximized(),
      focused: await current.isFocused(),
    });
  const stops = [
    await current.onResized(() => void tell()),
    await current.onFocusChanged(() => void tell()),
  ];
  await tell();
  return () => stops.forEach((stop) => stop());
}

export type MaximizeButton = 'none' | 'hover' | 'pressed';

export async function onMaximizeButton(
  handler: (state: MaximizeButton) => void,
): Promise<() => void> {
  requireTauri();
  return listen<MaximizeButton>('maximize-button', ({ payload }) =>
    handler(payload),
  );
}

/** Whether this page is the quick panel of the tray. */
export function isPanel() {
  return isTauri() && getCurrentWindow().label === 'panel';
}

export async function fitPanel(height: number): Promise<void> {
  requireTauri();
  await invoke('fit_panel', { height });
}

export async function hidePanel(): Promise<void> {
  requireTauri();
  await invoke('hide_panel');
}

export async function onPanelOpened(handler: () => void): Promise<() => void> {
  requireTauri();
  return listen('panel-opened', handler);
}

export async function showMainWindow(): Promise<void> {
  requireTauri();
  await invoke('show_main_window');
}

export async function quitApp(): Promise<void> {
  requireTauri();
  await invoke('quit');
}

/** The main window applies it, because it knows about unsaved lights. */
export async function askForTheme(id: number): Promise<void> {
  requireTauri();
  await emitTo('main', 'apply-theme', id);
}

export async function onThemeRequest(
  handler: (id: number) => void,
): Promise<() => void> {
  requireTauri();
  return listen<number>('apply-theme', ({ payload }) => handler(payload));
}

export async function tellThemeApplied(worked: boolean): Promise<void> {
  requireTauri();
  await emitTo('panel', 'theme-applied', worked);
}

export async function onThemeApplied(
  handler: (worked: boolean) => void,
): Promise<() => void> {
  requireTauri();
  return listen<boolean>('theme-applied', ({ payload }) => handler(payload));
}

export type Language = 'en' | 'uk' | 'ru';
export type LanguageChoice = 'auto' | Language;

/** What the user chose, and the language that results from it. */
export async function getLanguage(): Promise<{
  choice: LanguageChoice;
  language: Language;
}> {
  requireTauri();
  return invoke('get_language');
}

export async function setLanguage(choice: LanguageChoice): Promise<void> {
  requireTauri();
  await invoke('set_language', { choice });
}

export async function onLanguageChange(
  handler: (language: Language) => void,
): Promise<() => void> {
  requireTauri();
  return listen<Language>('language-changed', ({ payload }) =>
    handler(payload),
  );
}
