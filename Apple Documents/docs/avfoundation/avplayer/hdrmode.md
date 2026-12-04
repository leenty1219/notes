---
title: "AVPlayer.HDRMode"
path: /documentation/avfoundation/avplayer/hdrmode
url: https://developer.apple.com/documentation/avfoundation/avplayer/hdrmode
kind: struct
module: AVFoundation
platforms: "iOS 11.2+ (deprecated 26.0), iPadOS 11.2+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), tvOS 11.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# AVPlayer.HDRMode

*Structure*

A bitfield type that specifies an HDR mode.

**Availability:** iOS 11.2+ (deprecated 26.0), iPadOS 11.2+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), tvOS 11.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
struct HDRMode
```

## Overview

These modes define the available HDR modes. Query [`availableHDRModes`](availablehdrmodes.md) to find the HDR modes available for a device.

## Topics

### HDR modes

- [`hlg`](hdrmode/hlg.md) — The Hybrid Log-Gamma HDR mode is available. *(deprecated)*
- [`hdr10`](hdrmode/hdr10.md) — The HDR10 HDR mode is available. *(deprecated)*
- [`dolbyVision`](hdrmode/dolbyvision.md) — The Dolby Vision HDR mode is available. *(deprecated)*

### Initializers

- [`init(rawValue:)`](hdrmode/init(rawvalue_)~856649.md) — Creates an HDR mode with a string value. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Determining HDR playback eligibility

- [`eligibleForHDRPlayback`](eligibleforhdrplayback.md) — A Boolean value that indicates whether the current device can present content to an HDR display.
- [`availableHDRModes`](availablehdrmodes.md) — The HDR modes that are available for playback. *(deprecated)*
- [`eligibleForHDRPlaybackDidChangeNotification`](eligibleforhdrplaybackdidchangenotification.md) — A notification that’s posted whenever HDR playback eligibility changes.
