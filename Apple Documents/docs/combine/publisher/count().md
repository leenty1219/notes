---
title: "count()"
path: /documentation/combine/publisher/count()
url: https://developer.apple.com/documentation/combine/publisher/count()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# count()

*Instance Method*

Publishes the number of elements received from the upstream publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func count() -> Publishers.Count<Self>
```

## Return Value

A publisher that consumes all elements until the upstream publisher finishes, then emits a single value with the total number of elements received.

## Discussion

Use [`count()`](count().md) to determine the number of elements received from the upstream publisher before it completes:

```swift
let numbers = (0...10)
cancellable = numbers.publisher
    .count()
    .sink { print("\($0)") }

// Prints: "11"
```

## See Also

### Applying mathematical operations on elements

- [`max()`](max().md) — Publishes the maximum value received from the upstream publisher, after it finishes.
- [`max(by:)`](max(by_)~05d9c8.md) — Publishes the maximum value received from the upstream publisher, using the provided ordering closure.
- [`tryMax(by:)`](trymax(by_)~d1b795.md) — Publishes the maximum value received from the upstream publisher, using the provided error-throwing closure to order the items.
- [`min()`](min().md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`min(by:)`](min(by_)~c443e0.md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`tryMin(by:)`](trymin(by_)~a1f08d.md) — Publishes the minimum value received from the upstream publisher, using the provided error-throwing closure to order the items.
