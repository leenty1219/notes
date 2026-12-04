---
title: "isEnabled"
path: /documentation/avfoundation/avpartialasyncproperty/isenabled
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/isenabled
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# isEnabled

*Type Property*

A Boolean value that indicates whether the track is in an enabled state.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var isEnabled: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading track information

- [`formatDescriptions`](formatdescriptions.md) — The format descriptions of the media samples that a track references.
- [`isPlayable`](isplayable-6txa5.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether the track references sample data only within its container file.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`mediaCharacteristics`](mediacharacteristics.md) — The media characteristics for the track.
