---
title: "CMAudioDeviceClockCreateFromAudioDeviceID(allocator:deviceID:clockOut:)"
path: /documentation/coremedia/cmaudiodeviceclockcreatefromaudiodeviceid(allocator:deviceid:clockout:)
url: https://developer.apple.com/documentation/coremedia/cmaudiodeviceclockcreatefromaudiodeviceid(allocator:deviceid:clockout:)
kind: func
module: Core Media
platforms: "macOS 10.8+"
---

# CMAudioDeviceClockCreateFromAudioDeviceID(allocator:deviceID:clockOut:)

*Function*

Creates a clock that tracks playback through a Core Audio device with the specified identifier.

**Availability:** macOS 10.8+

```swift
func CMAudioDeviceClockCreateFromAudioDeviceID(allocator: CFAllocator?, deviceID: AudioDeviceID, clockOut: UnsafeMutablePointer<CMClock?>) -> OSStatus
```

## Parameters

- `allocator`: Allocator for the new clock; pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) or `NULL` to use the default allocator.
- `deviceID`: The [`AudioDeviceID`](../coreaudio/audiodeviceid.md) of the device for which to create a clock.
- `clockOut`: Upon return, a pointer to the newly created clock.

## Overview

> **Important**
>
> In Objective-C, you’re responsible for calling [`CFRelease`](../corefoundation/cfrelease.md) to release the clock returned in `clockOut`.

## See Also

### Creating Audio Clocks

- [`CMAudioClockCreate(allocator:clockOut:)`](cmaudioclockcreate(allocator_clockout_)~52d79f.md) — Creates a clock that advances at the same rate as audio output.
- [`CMAudioDeviceClockCreate(allocator:deviceUID:clockOut:)`](cmaudiodeviceclockcreate(allocator_deviceuid_clockout_)~af3cc6.md) — Creates a clock that tracks playback through a Core Audio device with the specified unique identifier.
