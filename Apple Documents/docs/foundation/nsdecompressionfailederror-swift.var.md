---
title: "NSDecompressionFailedError"
path: /documentation/foundation/nsdecompressionfailederror-swift.var
url: https://developer.apple.com/documentation/foundation/nsdecompressionfailederror-swift.var
kind: var
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSDecompressionFailedError

*Global Variable*

An error code value that indicates a failure to decompress data using the provided algorithm.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var NSDecompressionFailedError: Int { get }
```

## See Also

### Compressing and Decompressing Data

- [`compressed(using:)`](nsdata/compressed(using_)~c087c9.md) — Returns a new data object by compressing the data object’s bytes.
- [`decompressed(using:)`](nsdata/decompressed(using_)~77267a.md) — Returns a new data object by decompressing data object’s bytes.
- [`NSData.CompressionAlgorithm`](nsdata/compressionalgorithm.md) — An algorithm that indicates how to compress or decompress data.
- [`NSCompressionErrorMaximum`](nscompressionerrormaximum-swift.var.md) — The end of the range of error codes reserved for compression errors.
- [`NSCompressionErrorMinimum`](nscompressionerrorminimum-swift.var.md) — The start of the range of error codes reserved for compression errors.
- [`NSCompressionFailedError`](nscompressionfailederror-swift.var.md) — An error code value that indicates a failure to compress data using the provided algorithm.
