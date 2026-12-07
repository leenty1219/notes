---
title: "string(fromByteCount:countStyle:)"
path: /documentation/foundation/bytecountformatter/string(frombytecount:countstyle:)
url: https://developer.apple.com/documentation/foundation/bytecountformatter/string(frombytecount:countstyle:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromByteCount:countStyle:)

*Type Method*

Converts a byte count into the specified string format without creating an `NSNumber` object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func string(fromByteCount byteCount: Int64, countStyle: ByteCountFormatter.CountStyle) -> String
```

## Parameters

- `byteCount`: The byte count.
- `countStyle`: The formatter style. See [`ByteCountFormatter.CountStyle`](countstyle-swift.enum.md) for possible values.

## Return Value

A string containing the formatted `byteCount` value.

## See Also

### Related Documentation

- [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)

### Creating Strings from Byte Count

- [`string(fromByteCount:)`](string(frombytecount_)~82f051.md) — Converts a byte count into a string without creating an `NSNumber` object.
