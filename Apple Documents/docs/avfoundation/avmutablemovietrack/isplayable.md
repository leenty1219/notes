---
title: "isPlayable"
path: /documentation/avfoundation/avmutablemovietrack/isplayable
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/isplayable
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 1.0+"
---

# isPlayable

*Instance Property*

A Boolean value that indicates whether the track is playable in the current environment.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 1.0+

```swift
var isPlayable: Bool { get }
```

## See Also

### Accessing track information

- [`isDecodable`](isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the track’s container enables it.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file.
- [`hasProtectedContent`](hasprotectedcontent.md) — A Boolean value that indicates whether a track contains protected content.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`hasMediaCharacteristic(_:)`](hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic.
