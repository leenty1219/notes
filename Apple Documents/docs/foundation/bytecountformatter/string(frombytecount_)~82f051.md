---
title: "string(fromByteCount:)"
path: /documentation/foundation/bytecountformatter/string(frombytecount:)
url: https://developer.apple.com/documentation/foundation/bytecountformatter/string(frombytecount:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(fromByteCount:)

*Instance Method*

Converts a byte count into a string without creating an `NSNumber` object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(fromByteCount byteCount: Int64) -> String
```

## Parameters

- `byteCount`: The byte count.

## Return Value

A string containing the formatted `byteCount` value.

## See Also

### Creating Strings from Byte Count

- [`string(fromByteCount:countStyle:)`](string(frombytecount_countstyle_)~ff2219.md) — Converts a byte count into the specified string format without creating an `NSNumber` object.
