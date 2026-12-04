---
title: "allowsParallelizedExport"
path: /documentation/avfoundation/avassetexportsession/allowsparallelizedexport
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/allowsparallelizedexport
kind: property
module: AVFoundation
platforms: "macOS 14.0+"
---

# allowsParallelizedExport

*Instance Property*

A Boolean value that indicates whether the session can parallelize its export operation.

**Availability:** macOS 14.0+

```swift
var allowsParallelizedExport: Bool { get set }
```

## Discussion

This value is [`true`](../../swift/true.md) by default, which indicates that the export session is allowed to expedite its processing by using additional resources in parallel on select Mac systems. If parallelization isn’t achievable, export proceeds as normal.

> **Note**
>
>  Parallelized exports reduce the amount of time it takes to export media, but require additional power consumption. If your app requires opting out of the default behavior, set this value to [`false`](../../swift/false.md).

## See Also

### Configuring output

- [`supportedFileTypes`](supportedfiletypes.md) — An array containing the types of files the session can write.
- [`shouldOptimizeForNetworkUse`](shouldoptimizefornetworkuse.md) — A Boolean value that indicates whether to optimize the movie for network use.
- [`canPerformMultiplePassesOverSourceMediaData`](canperformmultiplepassesoversourcemediadata.md) — A Boolean value that indicates whether the export session can perform multiple passes over the source media to achieve better results.
- [`timeRange`](timerange.md) — The time range of the source asset to export.
- [`fileLengthLimit`](filelengthlimit.md) — The file length that the output of the session must not exceed.
- [`directoryForTemporaryFiles`](directoryfortemporaryfiles.md) — A directory suitable to store temporary files that the export process generates.
