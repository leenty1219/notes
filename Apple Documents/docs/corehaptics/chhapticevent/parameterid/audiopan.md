---
title: "audioPan"
path: /documentation/corehaptics/chhapticevent/parameterid/audiopan
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/parameterid/audiopan
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# audioPan

*Type Property*

The stereo panning of an audio event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let audioPan: CHHapticEvent.ParameterID
```

## Discussion

This parameter value ranges from -1.0 (panned hard left) to 1.0 (panned hard right). The default value is 0.0 (center panned).

## See Also

### Audio Event Parameter IDs

- [`audioVolume`](audiovolume.md) — The volume of an audio event.
- [`audioPitch`](audiopitch.md) — The pitch of an audio event.
- [`audioBrightness`](audiobrightness.md) — The high-frequency content of an audio event.
