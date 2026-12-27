import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';

// These types mirror src-tauri/src/devices/mod.rs.

export type Rgb = [number, number, number];

export type IntegrationState =
  'notImplemented' | 'connected' | 'disconnected' | 'error';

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
  ledCount: number;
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

export async function getAppVersion(): Promise<string> {
  requireTauri();
  return getVersion();
}
