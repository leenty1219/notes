---
title: "CMAudioClock"
path: /documentation/coremedia/cmaudioclock-api
url: https://developer.apple.com/documentation/coremedia/cmaudioclock-api
kind: collectionGroup
module: Core Media
---

# CMAudioClock

*API Collection*

A specialized reference clock that synchronizes with audio sources.

## Overview

An audio clock is a specialized [`CMClock`](cmclock.md) that you use to synchronize with audio sources. For details on clocks and synchronization, see [`CMClock`](cmclock.md).

## Topics

### Creating Audio Clocks

- [`CMAudioClockCreate(allocator:clockOut:)`](cmaudioclockcreate(allocator_clockout_)~52d79f.md) — Creates a clock that advances at the same rate as audio output.
- [`CMAudioDeviceClockCreate(allocator:deviceUID:clockOut:)`](cmaudiodeviceclockcreate(allocator_deviceuid_clockout_)~af3cc6.md) — Creates a clock that tracks playback through a Core Audio device with the specified unique identifier.
- [`CMAudioDeviceClockCreateFromAudioDeviceID(allocator:deviceID:clockOut:)`](cmaudiodeviceclockcreatefromaudiodeviceid(allocator_deviceid_clockout_)~0d56a0.md) — Creates a clock that tracks playback through a Core Audio device with the specified identifier.

### Configuring Audio Clocks

- [`CMAudioDeviceClockGetAudioDevice(_:deviceUIDOut:deviceIDOut:trackingDefaultDeviceOut:)`](cmaudiodeviceclockgetaudiodevice(__deviceuidout_deviceidout_trackingdefaultdeviceout_)~2e4e31.md) — Returns the Core Audio device the clock is tracking.
- [`CMAudioDeviceClockSetAudioDeviceUID(_:deviceUID:)`](cmaudiodeviceclocksetaudiodeviceuid(__deviceuid_)~488f30.md) — Changes the Core Audio device the clock is tracking by specifying a new device unique identifier.
- [`CMAudioDeviceClockSetAudioDeviceID(_:deviceID:)`](cmaudiodeviceclocksetaudiodeviceid(__deviceid_)~eb1a8e.md) — Changes the Core Audio device the clock is tracking by specifying a new device identifier.

## See Also

### Media Synchronization

- [CMClock](cmclock-api.md) — A reference clock you use to synchronize applications and devices.
- [CMTimebase](cmtimebase-api.md) — A model of a timeline under application control.
