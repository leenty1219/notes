---
title: "isSelfContained"
path: /documentation/avfoundation/avcompositiontrack/isselfcontained
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/isselfcontained
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isSelfContained

*Instance Property*

A Boolean value that indicates whether this track references sample data only within its container file.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var isSelfContained: Bool { get }
```

## See Also

### Accessing track information

- [`isPlayable`](isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the track’s container enables it.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`hasMediaCharacteristic(_:)`](hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic.
