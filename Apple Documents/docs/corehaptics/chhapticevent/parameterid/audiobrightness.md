---
title: "audioBrightness"
path: /documentation/corehaptics/chhapticevent/parameterid/audiobrightness
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/parameterid/audiobrightness
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# audioBrightness

*Type Property*

The high-frequency content of an audio event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let audioBrightness: CHHapticEvent.ParameterID
```

## Discussion

This parameter value ranges from 0.0 (maximum high-frequency reduction) to 1.0 (no high-frequency reduction). The default value is 1.0.

## See Also

### Audio Event Parameter IDs

- [`audioVolume`](audiovolume.md) — The volume of an audio event.
- [`audioPan`](audiopan.md) — The stereo panning of an audio event.
- [`audioPitch`](audiopitch.md) — The pitch of an audio event.
