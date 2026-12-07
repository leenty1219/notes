---
title: "metadata"
path: /documentation/avfoundation/avassetwriter/metadata
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/metadata
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# metadata

*Instance Property*

An array of metadata items to write to the output file.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var metadata: [AVMetadataItem] { get set }
```

## Discussion

You can’t modify this property value after writing starts.

## See Also

### Configuring output

- [`shouldOptimizeForNetworkUse`](shouldoptimizefornetworkuse.md) — A Boolean value that indicates whether to write the output file to make it more suitable for playback over a network.
- [`directoryForTemporaryFiles`](directoryfortemporaryfiles.md) — A directory to contain temporary files that the export process generates.
