---
title: "dataWithLength:"
path: /documentation/foundation/nsmutabledata/datawithlength:
url: https://developer.apple.com/documentation/foundation/nsmutabledata/datawithlength:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataWithLength:

*Type Method*

Creates and returns an mutable data object containing a given number of zeroed bytes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dataWithLength:(NSUInteger) length;
```

## Parameters

- `length`: The number of bytes the new data object initially contains.

## Return Value

A new `NSMutableData` object of `length` bytes, filled with zeros. The returned object has the same memory alignment guarantees as `malloc(_:)`.

## See Also

### Creating Mutable Data

- [`dataWithCapacity:`](datawithcapacity_~2c7160.md) — Creates and returns a mutable data object capable of holding the specified number of bytes.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an initialized mutable data object capable of holding the specified number of bytes.
- [`init(length:)`](init(length_)~14d30f.md) — Initializes and returns a mutable data object containing a given number of zeroed bytes.
