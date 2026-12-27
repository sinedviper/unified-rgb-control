import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';

// These types mirror src-tauri/src/devices/mod.rs and src-tauri/src/profiles/mod.rs.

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
  /** Data URL of a thumbnail. */
  picture: string | null;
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

/** Opens a file dialog; resolves to false if it is cancelled. */
export async function chooseProfilePicture(id: number): Promise<boolean> {
  return invoke('choose_profile_picture', { id });
}

export async function removeProfilePicture(id: number): Promise<void> {
  return invoke('remove_profile_picture', { id });
}

export async function getAppVersion(): Promise<string> {
  requireTauri();
  return getVersion();
}
