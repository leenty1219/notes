---
title: "fileLengthLimit"
path: /documentation/avfoundation/avassetexportsession/filelengthlimit
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/filelengthlimit
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+"
---

# fileLengthLimit

*Instance Property*

The file length that the output of the session must not exceed.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+

```swift
var fileLengthLimit: Int64 { get set }
```

## See Also

### Configuring output

- [`supportedFileTypes`](supportedfiletypes.md) — An array containing the types of files the session can write.
- [`allowsParallelizedExport`](allowsparallelizedexport.md) — A Boolean value that indicates whether the session can parallelize its export operation.
- [`shouldOptimizeForNetworkUse`](shouldoptimizefornetworkuse.md) — A Boolean value that indicates whether to optimize the movie for network use.
- [`canPerformMultiplePassesOverSourceMediaData`](canperformmultiplepassesoversourcemediadata.md) — A Boolean value that indicates whether the export session can perform multiple passes over the source media to achieve better results.
- [`timeRange`](timerange.md) — The time range of the source asset to export.
- [`directoryForTemporaryFiles`](directoryfortemporaryfiles.md) — A directory suitable to store temporary files that the export process generates.
