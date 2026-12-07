---
title: "copyBytes(to:count:)"
path: /documentation/foundation/dataprotocol/copybytes(to:count:)-45x1l
url: https://developer.apple.com/documentation/foundation/dataprotocol/copybytes(to:count:)-45x1l
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyBytes(to:count:)

*Instance Method*

Copies the provided number of bytes from the start of the type into a raw memory buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult func copyBytes(to ptr: UnsafeMutableRawBufferPointer, count: Int) -> Int
```

## Parameters

- `ptr`: A pointer to the raw memory buffer you want to copy the bytes into.
- `count`: The number of bytes to copy.

## Return Value

The number of bytes copied.
