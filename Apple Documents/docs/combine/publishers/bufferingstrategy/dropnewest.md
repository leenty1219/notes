---
title: "Publishers.BufferingStrategy.dropNewest"
path: /documentation/combine/publishers/bufferingstrategy/dropnewest
url: https://developer.apple.com/documentation/combine/publishers/bufferingstrategy/dropnewest
kind: case
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.BufferingStrategy.dropNewest

*Case*

When the buffer is full, discard the newly received element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case dropNewest
```

## See Also

### Buffering strategies

- [`Publishers.BufferingStrategy.dropOldest`](dropoldest.md) — When the buffer is full, discard the oldest element in the buffer.
- [`Publishers.BufferingStrategy.customError(_:)`](customerror(__)~95bb24.md) — When the buffer is full, execute the closure to provide a custom error.
