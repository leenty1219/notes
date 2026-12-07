---
title: "shouldOptimizeForNetworkUse"
path: /documentation/avfoundation/avassetexportsession/shouldoptimizefornetworkuse
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/shouldoptimizefornetworkuse
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# shouldOptimizeForNetworkUse

*Instance Property*

A Boolean value that indicates whether to optimize the movie for network use.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var shouldOptimizeForNetworkUse: Bool { get set }
```

## See Also

### Configuring output

- [`supportedFileTypes`](supportedfiletypes.md) — An array containing the types of files the session can write.
- [`allowsParallelizedExport`](allowsparallelizedexport.md) — A Boolean value that indicates whether the session can parallelize its export operation.
- [`canPerformMultiplePassesOverSourceMediaData`](canperformmultiplepassesoversourcemediadata.md) — A Boolean value that indicates whether the export session can perform multiple passes over the source media to achieve better results.
- [`timeRange`](timerange.md) — The time range of the source asset to export.
- [`fileLengthLimit`](filelengthlimit.md) — The file length that the output of the session must not exceed.
- [`directoryForTemporaryFiles`](directoryfortemporaryfiles.md) — A directory suitable to store temporary files that the export process generates.
