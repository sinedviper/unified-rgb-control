import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';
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
  zones: DeviceZone[];
}

export interface DeviceZone {
  /** Position in the device's zone list, used to address the zone. */
  index: number;
  name: string;
  /** Null if the device does not tell. */
  ledCount: number | null;
  color: Rgb | null;
  /** Percent. */
  brightness: number;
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
  { type: 'off' } | { type: 'static'; color: Rgb; brightness: number };

export interface Profile {
  id: number;
  name: string;
  colors: Rgb[];
  /** Data URL of a thumbnail of the display, with the layers. */
  picture: string | null;
  hasPicture: boolean;
  animated: boolean;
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
  /** Data URL of a thumbnail. */
  preview: string | null;
  /** Only for wallpapers of Wallpaper Engine. */
  engineTitle: string | null;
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
  lockScreen: Wallpaper | null;
  smooth: SmoothLook | null;
}

export type WindowsScreen = 'desktop' | 'lock';

export interface EngineWallpaper {
  title: string;
  file: string;
  preview: string | null;
}

/** Percent and degrees Celsius. Null if it cannot be read on this PC. */
export interface Readings {
  cpuLoad: number | null;
  memoryLoad: number | null;
  gpuLoad: number | null;
  gpuTemperature: number | null;
  gpuMemoryLoad: number | null;
}

/** What the readings belong to. Null if it cannot be read on this PC. */
export interface SystemInfo {
  os: string | null;
  cpu: string | null;
  memoryBytes: number;
  gpu: string | null;
  gpuMemoryBytes: number | null;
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

export async function applyLighting(
  target: LightingTarget,
  lighting: Lighting,
): Promise<void> {
  requireTauri();
  return invoke('apply_lighting', { ...target, lighting });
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

/** Null if Wallpaper Engine is not running. */
export async function getEngineWallpapers(): Promise<EngineWallpaper[] | null> {
  return invoke<EngineWallpaper[] | null>('get_engine_wallpapers');
}

export async function setEngineWallpaper(
  id: number,
  file: string,
): Promise<void> {
  return invoke('set_engine_wallpaper', { id, file });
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

export async function getSystemInfo(): Promise<SystemInfo> {
  return invoke<SystemInfo>('get_system_info');
}

/** Opens a file dialog; resolves to false if it is cancelled. */
export async function chooseProfilePicture(id: number): Promise<boolean> {
  return invoke('choose_profile_picture', { id });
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
