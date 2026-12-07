---
title: "CMAudioDeviceClockCreate(allocator:deviceUID:clockOut:)"
path: /documentation/coremedia/cmaudiodeviceclockcreate(allocator:deviceuid:clockout:)
url: https://developer.apple.com/documentation/coremedia/cmaudiodeviceclockcreate(allocator:deviceuid:clockout:)
kind: func
module: Core Media
platforms: "macOS 10.8+"
---

# CMAudioDeviceClockCreate(allocator:deviceUID:clockOut:)

*Function*

Creates a clock that tracks playback through a Core Audio device with the specified unique identifier.

**Availability:** macOS 10.8+

```swift
func CMAudioDeviceClockCreate(allocator: CFAllocator?, deviceUID: CFString?, clockOut: UnsafeMutablePointer<CMClock?>) -> OSStatus
```

## Parameters

- `allocator`: Allocator for the new clock; pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) or `NULL` to use the default allocator.
- `deviceUID`: The unique ID of the device for which to create a clock. Pass `NULL` to create a clock that tracks the default device.
- `clockOut`: Upon return, a pointer to the newly created clock.

## Discussion

When the associated device is completely stopped, the clock continues to advance, tracking [`CMClockGetHostTimeClock()`](cmclockgethosttimeclock().md) until the audio device starts up again.

> **Important**
>
>  In Objective-C, you’re responsible for calling [`CFRelease`](../corefoundation/cfrelease.md) to release the returned `clockOut`.

## See Also

### Creating Audio Clocks

- [`CMAudioClockCreate(allocator:clockOut:)`](cmaudioclockcreate(allocator_clockout_)~52d79f.md) — Creates a clock that advances at the same rate as audio output.
- [`CMAudioDeviceClockCreateFromAudioDeviceID(allocator:deviceID:clockOut:)`](cmaudiodeviceclockcreatefromaudiodeviceid(allocator_deviceid_clockout_)~0d56a0.md) — Creates a clock that tracks playback through a Core Audio device with the specified identifier.
