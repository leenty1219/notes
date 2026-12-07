---
title: "hasMediaCharacteristic(_:)"
path: /documentation/avfoundation/avcompositiontrack/hasmediacharacteristic(_:)
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/hasmediacharacteristic(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hasMediaCharacteristic(_:)

*Instance Method*

Returns a Boolean value that indicates whether the track references media with the specified media characteristic.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func hasMediaCharacteristic(_ mediaCharacteristic: AVMediaCharacteristic) -> Bool
```

## Parameters

- `mediaCharacteristic`: The media characteristic of interest.

## Return Value

[`true`](../../swift/true.md) if the track references media with the specified characteristic; otherwise, [`false`](../../swift/false.md).

## See Also

### Accessing track information

- [`isPlayable`](isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the track’s container enables it.
- [`isSelfContained`](isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file.
- [`totalSampleDataLength`](totalsampledatalength.md) — The total number of bytes of sample data the track requires.
