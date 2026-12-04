---
title: "getBytes(_:)"
path: /documentation/foundation/nsdata/getbytes(_:)
url: https://developer.apple.com/documentation/foundation/nsdata/getbytes(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# getBytes(_:)

*Instance Method*

Copies a data object’s contents into a given buffer.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func getBytes(_ buffer: UnsafeMutableRawPointer)
```

## Parameters

- `buffer`: A buffer into which to copy the receiver’s data. The buffer must be at least [`length`](length.md) bytes.

## Discussion

You can see a sample using this method in [Working With Binary Data](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/BinaryData/Tasks/WorkingBinaryData.html#//apple_ref/doc/uid/20000717).

## See Also

### Related Documentation

- [`description`](description.md) — A string that contains a hexadecimal representation of the data object’s contents in a property list format.

### Accessing Underlying Bytes

- [`bytes`](bytes.md) — A pointer to the data object’s contents.
- [`enumerateBytes(_:)`](enumeratebytes(__)~6bc357.md) — Enumerates each range of bytes in the data object using a block.
- [`getBytes(_:length:)`](getbytes(__length_)~9eccec.md) — Copies a number of bytes from the start of the data object into a given buffer.
- [`getBytes(_:range:)`](getbytes(__range_)~6b5e62.md) — Copies a range of bytes from the data object into a given buffer.
