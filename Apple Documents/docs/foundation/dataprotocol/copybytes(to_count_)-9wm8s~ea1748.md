---
title: "copyBytes(to:count:)"
path: /documentation/foundation/dataprotocol/copybytes(to:count:)-9wm8s
url: https://developer.apple.com/documentation/foundation/dataprotocol/copybytes(to:count:)-9wm8s
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyBytes(to:count:)

*Instance Method*

Copies the provided number of bytes from the start of the type into a typed memory buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@discardableResult func copyBytes<DestinationType>(to ptr: UnsafeMutableBufferPointer<DestinationType>, count: Int) -> Int
```

## Parameters

- `ptr`: A typed pointer to the buffer you want to copy the bytes into.
- `count`: The number of bytes to copy.

## Return Value

The number of bytes copied.
