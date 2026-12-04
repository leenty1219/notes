---
title: "audioSamplePacketRefreshCount"
path: /documentation/avfoundation/avsamplecursoraudiodependencyinfo/audiosamplepacketrefreshcount
url: https://developer.apple.com/documentation/avfoundation/avsamplecursoraudiodependencyinfo/audiosamplepacketrefreshcount
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# audioSamplePacketRefreshCount

*Instance Property*

The number of samples, starting at the current sample, that must be fed to the decoder to achieve full decoder refresh.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var audioSamplePacketRefreshCount: Int
```

## Discussion

The value of [`audioSampleIsIndependentlyDecodable`](audiosampleisindependentlydecodable.md) must be [`true`](../../swift/true.md) for this value to take effect.

The value of this property is `0` for Immediate Playout Frames (IPFs).

## See Also

### Querying independent decodability

- [`audioSampleIsIndependentlyDecodable`](audiosampleisindependentlydecodable.md) — A Boolean value indicating whether the sample is independently decodable.
