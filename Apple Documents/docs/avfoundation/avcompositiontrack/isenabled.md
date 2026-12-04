---
title: "isEnabled"
path: /documentation/avfoundation/avcompositiontrack/isenabled
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/isenabled
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isEnabled

*Instance Property*

A Boolean value that indicates whether the track’s container enables it.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var isEnabled: Bool { get }
```

## Discussion

For file-based media, you can change its [`isEnabled`](../avplayeritemtrack/isenabled.md) presentation state using [`AVPlayerItemTrack`](../avplayeritemtrack.md).

## See Also

### Accessing track information

- [`isPlayable`](isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`hasMediaCharacteristic(_:)`](hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic.
