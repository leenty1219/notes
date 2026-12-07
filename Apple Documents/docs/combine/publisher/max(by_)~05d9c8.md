---
title: "max(by:)"
path: /documentation/combine/publisher/max(by:)
url: https://developer.apple.com/documentation/combine/publisher/max(by:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# max(by:)

*Instance Method*

Publishes the maximum value received from the upstream publisher, using the provided ordering closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func max(by areInIncreasingOrder: @escaping (Self.Output, Self.Output) -> Bool) -> Publishers.Comparison<Self>
```

## Parameters

- `areInIncreasingOrder`: A closure that receives two elements and returns true if they’re in increasing order.

## Return Value

A publisher that publishes the maximum value received from the upstream publisher, after the upstream publisher finishes.

## Discussion

Use [`max(by:)`](max(by_)~05d9c8.md) to determine the maximum value of elements received from the upstream publisher based on an ordering closure you specify.

In the example below, an array publishes enumeration elements representing playing card ranks. The [`max(by:)`](max(by_)~05d9c8.md) operator compares the current and next elements using the `rawValue` property of each enumeration value in the user supplied closure and prints the maximum value found after publishing all of the elements.

```swift
enum Rank: Int {
    case ace = 1, two, three, four, five, six, seven, eight, nine, ten, jack, queen, king
}

let cards: [Rank] = [.five, .queen, .ace, .eight, .jack]
cancellable = cards.publisher
    .max {
        return  $0.rawValue > $1.rawValue
    }
    .sink { print("\($0)") }

// Prints: "queen"
```

After this publisher receives a request for more than 0 items, it requests unlimited items from its upstream publisher.

## See Also

### Applying mathematical operations on elements

- [`count()`](count().md) — Publishes the number of elements received from the upstream publisher.
- [`max()`](max().md) — Publishes the maximum value received from the upstream publisher, after it finishes.
- [`tryMax(by:)`](trymax(by_)~d1b795.md) — Publishes the maximum value received from the upstream publisher, using the provided error-throwing closure to order the items.
- [`min()`](min().md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`min(by:)`](min(by_)~c443e0.md) — Publishes the minimum value received from the upstream publisher, after it finishes.
- [`tryMin(by:)`](trymin(by_)~a1f08d.md) — Publishes the minimum value received from the upstream publisher, using the provided error-throwing closure to order the items.
