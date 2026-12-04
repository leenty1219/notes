---
title: "max()"
path: /documentation/combine/publisher/max()
url: https://developer.apple.com/documentation/combine/publisher/max()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# max()

*Instance Method*

Publishes the maximum value received from the upstream publisher, after it finishes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func max() -> Publishers.Comparison<Self>
```

## Return Value

A publisher that publishes the maximum value received from the upstream publisher, after the upstream publisher finishes.

## Discussion

Use [`max()`](max().md) to determine the maximum value in the stream of elements from an upstream publisher.

In the example below, the [`max()`](max().md) operator emits a value when the publisher finishes, that value is the maximum of the values received from upstream, which is `10`.

```swift
let numbers = [0, 10, 5]
cancellable = numbers.publisher
    .max()
    .sink { print("\($0)") }

// Prints: "10"
```

After this publisher receives a request for more than 0 items, it requests unlimited items from its upstream publisher.

## See Also

### Applying mathematical operations on elements

- [`count()`](count().md) — Publishes the number of elements received from the upstream publisher.
- [`max(by:)`](max(by_)~05d9c8.md) — Publishes the maximum value received from the upstream publisher, using the provided ordering closure.
- [`tryMax(by:)`](trymax(by_)~d1b795.md) — Publishes the maximum value received from the upstream publisher, using the provided error-throwing closure to order the items.
- [`min()`](min().md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`min(by:)`](min(by_)~c443e0.md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`tryMin(by:)`](trymin(by_)~a1f08d.md) — Publishes the minimum value received from the upstream publisher, using the provided error-throwing closure to order the items.
