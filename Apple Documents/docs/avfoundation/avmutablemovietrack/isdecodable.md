---
title: "isDecodable"
path: /documentation/avfoundation/avmutablemovietrack/isdecodable
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/isdecodable
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# isDecodable

*Instance Property*

A Boolean value that indicates whether the track is decodable in the current environment.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
var isDecodable: Bool { get }
```

## Discussion

When this property is [`true`](../../swift/true.md), the system can decode the track, even if decoding may be too slow for real-time playback.

## See Also

### Accessing track information

- [`isPlayable`](isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the track’s container enables it.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file.
- [`hasProtectedContent`](hasprotectedcontent.md) — A Boolean value that indicates whether a track contains protected content.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`hasMediaCharacteristic(_:)`](hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic.
