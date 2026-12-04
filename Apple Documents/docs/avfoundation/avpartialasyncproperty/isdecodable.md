---
title: "isDecodable"
path: /documentation/avfoundation/avpartialasyncproperty/isdecodable
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/isdecodable
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# isDecodable

*Type Property*

A Boolean value that indicates whether the track is decodable in the current environment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var isDecodable: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

When this property is [`true`](../../swift/true.md), the system can decode the track, even if decoding may be too slow for real-time playback.

## See Also

### Loading track information

- [`formatDescriptions`](formatdescriptions.md) — The format descriptions of the media samples that a track references.
- [`isPlayable`](isplayable-6txa5.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the track is in an enabled state.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether the track references sample data only within its container file.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`mediaCharacteristics`](mediacharacteristics.md) — The media characteristics for the track.
