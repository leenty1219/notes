---
title: "Publishers.BufferingStrategy.dropOldest"
path: /documentation/combine/publishers/bufferingstrategy/dropoldest
url: https://developer.apple.com/documentation/combine/publishers/bufferingstrategy/dropoldest
kind: case
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.BufferingStrategy.dropOldest

*Case*

When the buffer is full, discard the oldest element in the buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case dropOldest
```

## See Also

### Buffering strategies

- [`Publishers.BufferingStrategy.dropNewest`](dropnewest.md) — When the buffer is full, discard the newly received element.
- [`Publishers.BufferingStrategy.customError(_:)`](customerror(__)~95bb24.md) — When the buffer is full, execute the closure to provide a custom error.
