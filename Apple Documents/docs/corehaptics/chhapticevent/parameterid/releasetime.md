---
title: "releaseTime"
path: /documentation/corehaptics/chhapticevent/parameterid/releasetime
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/parameterid/releasetime
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# releaseTime

*Type Property*

The time at which to begin fading the haptic pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let releaseTime: CHHapticEvent.ParameterID
```

## Discussion

Specify the release time relative to the current time (`t = 0`), in seconds. It indicates when the pattern’s decay process begins. Its value ranges from `0` to `1`, with a default value of `0`.

## See Also

### Haptic Event Parameter IDs

- [`hapticIntensity`](hapticintensity.md) — The strength of a haptic event.
- [`hapticSharpness`](hapticsharpness.md) — The feel of a haptic event.
- [`attackTime`](attacktime.md) — The time at which a haptic pattern’s intensity begins increasing.
- [`decayTime`](decaytime.md) — The time at which a haptic pattern’s intensity begins decreasing.
- [`sustained`](sustained.md) — A Boolean value that indicates whether to sustain a haptic event for its specified duration.
