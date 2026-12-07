---
title: "supportedFileTypes"
path: /documentation/avfoundation/avassetexportsession/supportedfiletypes
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/supportedfiletypes
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# supportedFileTypes

*Instance Property*

An array containing the types of files the session can write.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var supportedFileTypes: [AVFileType] { get }
```

## See Also

### Configuring output

- [`allowsParallelizedExport`](allowsparallelizedexport.md) — A Boolean value that indicates whether the session can parallelize its export operation.
- [`shouldOptimizeForNetworkUse`](shouldoptimizefornetworkuse.md) — A Boolean value that indicates whether to optimize the movie for network use.
- [`canPerformMultiplePassesOverSourceMediaData`](canperformmultiplepassesoversourcemediadata.md) — A Boolean value that indicates whether the export session can perform multiple passes over the source media to achieve better results.
- [`timeRange`](timerange.md) — The time range of the source asset to export.
- [`fileLengthLimit`](filelengthlimit.md) — The file length that the output of the session must not exceed.
- [`directoryForTemporaryFiles`](directoryfortemporaryfiles.md) — A directory suitable to store temporary files that the export process generates.
