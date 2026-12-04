---
title: "init(count:)"
path: /documentation/foundation/data/init(count:)
url: https://developer.apple.com/documentation/foundation/data/init(count:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(count:)

*Initializer*

Creates a new data buffer with the specified count of zeroed bytes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(count: Int)
```

## Parameters

- `count`: The number of bytes the data initially contains.

## See Also

### Creating Empty Data

- [`init()`](init().md) — Creates an empty data buffer.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Creates an empty data buffer of a specified size.
- [`resetBytes(in:)`](resetbytes(in_)~aa5c3a.md) — Sets a region of the data buffer to `0`.
