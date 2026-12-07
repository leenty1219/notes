---
title: "getBytes(_:length:)"
path: /documentation/foundation/nsdata/getbytes(_:length:)
url: https://developer.apple.com/documentation/foundation/nsdata/getbytes(_:length:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getBytes(_:length:)

*Instance Method*

Copies a number of bytes from the start of the data object into a given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getBytes(_ buffer: UnsafeMutableRawPointer, length: Int)
```

## Parameters

- `buffer`: A buffer into which to copy data.
- `length`: The number of bytes from the start of the receiver’s data to copy to `buffer`.

## Discussion

The number of bytes copied is the smaller of the `length` parameter and the [`length`](length.md) of the data encapsulated in the object.

## See Also

### Related Documentation

- [`description`](description.md) — A string that contains a hexadecimal representation of the data object’s contents in a property list format.

### Accessing Underlying Bytes

- [`bytes`](bytes.md) — A pointer to the data object’s contents.
- [`enumerateBytes(_:)`](enumeratebytes(__)~6bc357.md) — Enumerates each range of bytes in the data object using a block.
- [`getBytes(_:)`](getbytes(__)~e59983.md) — Copies a data object’s contents into a given buffer. *(deprecated)*
- [`getBytes(_:range:)`](getbytes(__range_)~6b5e62.md) — Copies a range of bytes from the data object into a given buffer.
