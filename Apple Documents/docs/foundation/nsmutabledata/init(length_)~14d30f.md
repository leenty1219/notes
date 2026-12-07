---
title: "init(length:)"
path: /documentation/foundation/nsmutabledata/init(length:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/init(length:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(length:)

*Initializer*

Initializes and returns a mutable data object containing a given number of zeroed bytes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(length: Int)
```

## Parameters

- `length`: The number of bytes the object initially contains.

## Return Value

An initialized `NSMutableData` object containing `length` zeroed bytes. The returned object has the same memory alignment guarantees as `malloc(_:)`.

## See Also

### Creating Mutable Data

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an initialized mutable data object capable of holding the specified number of bytes.
