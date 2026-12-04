---
title: "totalSampleDataLength"
path: /documentation/avfoundation/avmutablemovietrack/totalsampledatalength
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/totalsampledatalength
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# totalSampleDataLength

*Instance Property*

The total number of bytes of sample data the track requires.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var totalSampleDataLength: Int64 { get }
```

## Discussion

The value may be `0` if the framework can’t determine the total sample data length.

## See Also

### Accessing track information

- [`isPlayable`](isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the track’s container enables it.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file.
- [`hasProtectedContent`](hasprotectedcontent.md) — A Boolean value that indicates whether a track contains protected content.
- [`hasMediaCharacteristic(_:)`](hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic.
