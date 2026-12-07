---
title: "enumerateBytes(_:)"
path: /documentation/foundation/nsdata/enumeratebytes(_:)
url: https://developer.apple.com/documentation/foundation/nsdata/enumeratebytes(_:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateBytes(_:)

*Instance Method*

Enumerates each range of bytes in the data object using a block.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateBytes(_ block: (UnsafeRawPointer, NSRange, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `block`: The block to apply to byte ranges in the array.

  The block takes three arguments:

  - **bytes**: The bytes for the current range. This pointer is valid until the data object is deallocated.
- **byteRange**: The range of the current data bytes.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the data. The stop argument is an out-only argument. You should only ever set this Boolean to [`true`](../../swift/true.md) within the Block.

## Discussion

The enumeration block is called once for each contiguous region of memory in the receiver (once total for a contiguous [NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169) object), until either all bytes have been enumerated, or the `stop` parameter is set to [`true`](../../swift/true.md).

## See Also

### Accessing Underlying Bytes

- [`bytes`](bytes.md) — A pointer to the data object’s contents.
- [`getBytes(_:)`](getbytes(__)~e59983.md) — Copies a data object’s contents into a given buffer. *(deprecated)*
- [`getBytes(_:length:)`](getbytes(__length_)~9eccec.md) — Copies a number of bytes from the start of the data object into a given buffer.
- [`getBytes(_:range:)`](getbytes(__range_)~6b5e62.md) — Copies a range of bytes from the data object into a given buffer.
