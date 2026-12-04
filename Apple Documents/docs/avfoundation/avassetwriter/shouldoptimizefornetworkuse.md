---
title: "shouldOptimizeForNetworkUse"
path: /documentation/avfoundation/avassetwriter/shouldoptimizefornetworkuse
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/shouldoptimizefornetworkuse
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# shouldOptimizeForNetworkUse

*Instance Property*

A Boolean value that indicates whether to write the output file to make it more suitable for playback over a network.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var shouldOptimizeForNetworkUse: Bool { get set }
```

## Discussion

Setting this value to [`true`](../../swift/true.md) writes the output file in a form that enables a player to begin playing the media after downloading only a small portion of it.

## See Also

### Configuring output

- [`metadata`](metadata.md) — An array of metadata items to write to the output file.
- [`directoryForTemporaryFiles`](directoryfortemporaryfiles.md) — A directory to contain temporary files that the export process generates.
