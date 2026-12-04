---
title: "makeContiguous(allocator:deallocator:flags:)"
path: /documentation/coremedia/cmblockbufferprotocol/makecontiguous(allocator:deallocator:flags:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferprotocol/makecontiguous(allocator:deallocator:flags:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# makeContiguous(allocator:deallocator:flags:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func makeContiguous(allocator: @escaping CMBlockBuffer.CustomBlockAllocator, deallocator: @escaping CMBlockBuffer.CustomBlockDeallocator, flags: CMBlockBuffer.Flags = []) throws -> CMBlockBuffer
```

## See Also

### Modifying a Block Buffer

- [`copyDataBytes(to:)`](copydatabytes(to_)~2de5c5.md)
- [`dataBytes()`](databytes().md)
- [`fillDataBytes(with:)`](filldatabytes(with_)~7cba18.md)
- [`replaceDataBytes(with:)`](replacedatabytes(with_)~45a916.md)
- [`isContiguous`](iscontiguous.md)
- [`makeContiguous(allocator:flags:)`](makecontiguous(allocator_flags_)~484885.md)
- [`withContiguousStorage(_:)`](withcontiguousstorage(__)~6a5eb4.md)
