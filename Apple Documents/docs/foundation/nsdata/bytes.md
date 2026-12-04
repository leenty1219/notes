---
title: "bytes"
path: /documentation/foundation/nsdata/bytes
url: https://developer.apple.com/documentation/foundation/nsdata/bytes
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bytes

*Instance Property*

A pointer to the data object’s contents.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bytes: UnsafeRawPointer { get }
```

## Discussion

If the [`length`](length.md) of the [NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169) object is 0, this property returns `nil`.

For an immutable data object, the returned pointer is valid until the data object is deallocated. For a mutable data object, the returned pointer is valid until the data object is deallocated or the data is mutated.

## See Also

### Related Documentation

- [`description`](description.md) — A string that contains a hexadecimal representation of the data object’s contents in a property list format.

### Accessing Underlying Bytes

- [`enumerateBytes(_:)`](enumeratebytes(__)~6bc357.md) — Enumerates each range of bytes in the data object using a block.
- [`getBytes(_:)`](getbytes(__)~e59983.md) — Copies a data object’s contents into a given buffer. *(deprecated)*
- [`getBytes(_:length:)`](getbytes(__length_)~9eccec.md) — Copies a number of bytes from the start of the data object into a given buffer.
- [`getBytes(_:range:)`](getbytes(__range_)~6b5e62.md) — Copies a range of bytes from the data object into a given buffer.
