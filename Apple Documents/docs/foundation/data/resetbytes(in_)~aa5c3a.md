---
title: "resetBytes(in:)"
path: /documentation/foundation/data/resetbytes(in:)
url: https://developer.apple.com/documentation/foundation/data/resetbytes(in:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resetBytes(in:)

*Instance Method*

Sets a region of the data buffer to `0`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func resetBytes(in range: Range<Data.Index>)
```

## Parameters

- `range`: The range in the data to set to `0`.

## Discussion

If `range` exceeds the bounds of the data, then the data is resized to fit.

## See Also

### Creating Empty Data

- [`init()`](init().md) — Creates an empty data buffer.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Creates an empty data buffer of a specified size.
- [`init(count:)`](init(count_)~18323c.md) — Creates a new data buffer with the specified count of zeroed bytes.
