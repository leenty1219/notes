---
title: "withContiguousStorage(_:)"
path: /documentation/coremedia/cmblockbufferprotocol/withcontiguousstorage(_:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferprotocol/withcontiguousstorage(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# withContiguousStorage(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func withContiguousStorage<R>(_ body: (UnsafeRawBufferPointer) throws -> R) throws -> R
```

## See Also

### Modifying a Block Buffer

- [`copyDataBytes(to:)`](copydatabytes(to_)~2de5c5.md)
- [`dataBytes()`](databytes().md)
- [`fillDataBytes(with:)`](filldatabytes(with_)~7cba18.md)
- [`replaceDataBytes(with:)`](replacedatabytes(with_)~45a916.md)
- [`isContiguous`](iscontiguous.md)
- [`makeContiguous(allocator:deallocator:flags:)`](makecontiguous(allocator_deallocator_flags_)~4df98f.md)
- [`makeContiguous(allocator:flags:)`](makecontiguous(allocator_flags_)~484885.md)
