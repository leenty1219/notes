---
title: "audioVolume"
path: /documentation/corehaptics/chhapticevent/parameterid/audiovolume
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/parameterid/audiovolume
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# audioVolume

*Type Property*

The volume of an audio event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let audioVolume: CHHapticEvent.ParameterID
```

## Discussion

This parameter value ranges from 0.0 (silent) to 1.0 (maximum volume).

## See Also

### Audio Event Parameter IDs

- [`audioPan`](audiopan.md) — The stereo panning of an audio event.
- [`audioPitch`](audiopitch.md) — The pitch of an audio event.
- [`audioBrightness`](audiobrightness.md) — The high-frequency content of an audio event.
