---
title: "audioSampleIsIndependentlyDecodable"
path: /documentation/avfoundation/avsamplecursoraudiodependencyinfo/audiosampleisindependentlydecodable
url: https://developer.apple.com/documentation/avfoundation/avsamplecursoraudiodependencyinfo/audiosampleisindependentlydecodable
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# audioSampleIsIndependentlyDecodable

*Instance Property*

A Boolean value indicating whether the sample is independently decodable.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var audioSampleIsIndependentlyDecodable: ObjCBool
```

## Discussion

The value of this property is [`true`](../../swift/true.md) for Immediate Playout Frames (IPFs) and Independent Frames (IFs).

## See Also

### Querying independent decodability

- [`audioSamplePacketRefreshCount`](audiosamplepacketrefreshcount.md) — The number of samples, starting at the current sample, that must be fed to the decoder to achieve full decoder refresh.
