---
title: "directoryForTemporaryFiles"
path: /documentation/avfoundation/avassetexportsession/directoryfortemporaryfiles
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/directoryfortemporaryfiles
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# directoryForTemporaryFiles

*Instance Property*

A directory suitable to store temporary files that the export process generates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var directoryForTemporaryFiles: URL? { get set }
```

## See Also

### Configuring output

- [`supportedFileTypes`](supportedfiletypes.md) — An array containing the types of files the session can write.
- [`allowsParallelizedExport`](allowsparallelizedexport.md) — A Boolean value that indicates whether the session can parallelize its export operation.
- [`shouldOptimizeForNetworkUse`](shouldoptimizefornetworkuse.md) — A Boolean value that indicates whether to optimize the movie for network use.
- [`canPerformMultiplePassesOverSourceMediaData`](canperformmultiplepassesoversourcemediadata.md) — A Boolean value that indicates whether the export session can perform multiple passes over the source media to achieve better results.
- [`timeRange`](timerange.md) — The time range of the source asset to export.
- [`fileLengthLimit`](filelengthlimit.md) — The file length that the output of the session must not exceed.
