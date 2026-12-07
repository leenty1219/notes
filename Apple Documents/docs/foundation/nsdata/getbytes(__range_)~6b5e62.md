---
title: "getBytes(_:range:)"
path: /documentation/foundation/nsdata/getbytes(_:range:)
url: https://developer.apple.com/documentation/foundation/nsdata/getbytes(_:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getBytes(_:range:)

*Instance Method*

Copies a range of bytes from the data object into a given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getBytes(_ buffer: UnsafeMutableRawPointer, range: NSRange)
```

## Parameters

- `buffer`: A buffer into which to copy data.
- `range`: The range of bytes in the receiver’s data to copy to `buffer`. The range must lie within the range of bytes of the receiver’s data.

## Discussion

If `range` isn’t within the receiver’s range of bytes, an [`rangeException`](../nsexceptionname/rangeexception.md) is raised.

## See Also

### Related Documentation

- [`description`](description.md) — A string that contains a hexadecimal representation of the data object’s contents in a property list format.

### Accessing Underlying Bytes

- [`bytes`](bytes.md) — A pointer to the data object’s contents.
- [`enumerateBytes(_:)`](enumeratebytes(__)~6bc357.md) — Enumerates each range of bytes in the data object using a block.
- [`getBytes(_:)`](getbytes(__)~e59983.md) — Copies a data object’s contents into a given buffer. *(deprecated)*
- [`getBytes(_:length:)`](getbytes(__length_)~9eccec.md) — Copies a number of bytes from the start of the data object into a given buffer.
