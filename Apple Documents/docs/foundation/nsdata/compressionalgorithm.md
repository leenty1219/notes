---
title: "NSData.CompressionAlgorithm"
path: /documentation/foundation/nsdata/compressionalgorithm
url: https://developer.apple.com/documentation/foundation/nsdata/compressionalgorithm
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSData.CompressionAlgorithm

*Enumeration*

An algorithm that indicates how to compress or decompress data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum CompressionAlgorithm
```

## Overview

Choose an algorithm that best suits the needs of your app:

- [`NSData.CompressionAlgorithm.lzfse`](compressionalgorithm/lzfse.md) — The algorithm offers faster speed and generally achieves better compression than   [`NSData.CompressionAlgorithm.zlib`](compressionalgorithm/zlib.md). However, it is slower than [`NSData.CompressionAlgorithm.lz4`](compressionalgorithm/lz4.md) and doesn’t compress as well as [`NSData.CompressionAlgorithm.lzma`](compressionalgorithm/lzma.md).
- [`NSData.CompressionAlgorithm.zlib`](compressionalgorithm/zlib.md) — Use this algorithm if your app requires interoperability with non-Apple devices. For example, if you are transferering data to another device where it needs to be compressed or decompressed.
- [`NSData.CompressionAlgorithm.lz4`](compressionalgorithm/lz4.md) — Use this algorithm if speed is critical, and you’re willing to sacrifice compression ratio to achieve it.
- [`NSData.CompressionAlgorithm.lzma`](compressionalgorithm/lzma.md) — Use this algorithm if compression ratio is critical, and you’re willing to sacrifice speed to achieve it. It is an order of magnitude slower for both compression and decompression than other choices.

## Topics

### Algorithms

- [`NSData.CompressionAlgorithm.lz4`](compressionalgorithm/lz4.md) — The LZ4 compression algorithm, recommended for fast compression.
- [`NSData.CompressionAlgorithm.lzfse`](compressionalgorithm/lzfse.md) — The LZFSE compression algorithm, recommended for use on Apple platforms.
- [`NSData.CompressionAlgorithm.lzma`](compressionalgorithm/lzma.md) — The LZMA compression algorithm, recommended for high-compression ratio.
- [`NSData.CompressionAlgorithm.zlib`](compressionalgorithm/zlib.md) — The zlib compression algorithm, recommended for cross-platform compression.

### Initializers

- [`init(rawValue:)`](compressionalgorithm/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Compressing and Decompressing Data

- [`compressed(using:)`](compressed(using_)~c087c9.md) — Returns a new data object by compressing the data object’s bytes.
- [`decompressed(using:)`](decompressed(using_)~77267a.md) — Returns a new data object by decompressing data object’s bytes.
- [`NSCompressionErrorMaximum`](../nscompressionerrormaximum-swift.var.md) — The end of the range of error codes reserved for compression errors.
- [`NSCompressionErrorMinimum`](../nscompressionerrorminimum-swift.var.md) — The start of the range of error codes reserved for compression errors.
- [`NSCompressionFailedError`](../nscompressionfailederror-swift.var.md) — An error code value that indicates a failure to compress data using the provided algorithm.
- [`NSDecompressionFailedError`](../nsdecompressionfailederror-swift.var.md) — An error code value that indicates a failure to decompress data using the provided algorithm.
