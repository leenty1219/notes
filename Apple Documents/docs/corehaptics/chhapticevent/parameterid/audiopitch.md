---
title: "audioPitch"
path: /documentation/corehaptics/chhapticevent/parameterid/audiopitch
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/parameterid/audiopitch
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# audioPitch

*Type Property*

The pitch of an audio event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let audioPitch: CHHapticEvent.ParameterID
```

## Discussion

This parameter value ranges from -1.0 (lowest pitch) to 1.0 (highest pitch).

## See Also

### Audio Event Parameter IDs

- [`audioVolume`](audiovolume.md) — The volume of an audio event.
- [`audioPan`](audiopan.md) — The stereo panning of an audio event.
- [`audioBrightness`](audiobrightness.md) — The high-frequency content of an audio event.
