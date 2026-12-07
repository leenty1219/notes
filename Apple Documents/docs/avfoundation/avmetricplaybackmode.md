---
title: "AVMetricPlaybackMode"
path: /documentation/avfoundation/avmetricplaybackmode
url: https://developer.apple.com/documentation/avfoundation/avmetricplaybackmode
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMetricPlaybackMode

*Enumeration*

These constants are the possible playback modes returned by the property “mode” on AVMetricPlaybackModeSwitchEvent

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum AVMetricPlaybackMode
```

## Topics

### Creating a playback mode

- [`init(rawValue:)`](avmetricplaybackmode/init(rawvalue_)~856649.md)

### Playback modes

- [`AVMetricPlaybackMode.local`](avmetricplaybackmode/local.md) — Indicates that playback is local.
- [`AVMetricPlaybackMode.airPlayVideo`](avmetricplaybackmode/airplayvideo.md) — Indicates that playback is via AirPlay Video.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Playback mode

- [`AVMetricPlaybackModeSwitchEvent`](avmetricplaybackmodeswitchevent.md) — Represents a change in playback state, entering one of AVMetricPlaybackMode
