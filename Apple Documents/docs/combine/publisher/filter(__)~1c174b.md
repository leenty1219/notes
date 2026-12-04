---
title: "filter(_:)"
path: /documentation/combine/publisher/filter(_:)
url: https://developer.apple.com/documentation/combine/publisher/filter(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# filter(_:)

*Instance Method*

Republishes all elements that match a provided closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func filter(_ isIncluded: @escaping (Self.Output) -> Bool) -> Publishers.Filter<Self>
```

## Parameters

- `isIncluded`: A closure that takes one element and returns a Boolean value indicating whether to republish the element.

## Return Value

A publisher that republishes all elements that satisfy the closure.

## Mentioned in

- [Receiving and Handling Events with Combine](../receiving-and-handling-events-with-combine.md)
- [Routing Notifications to Combine Subscribers](../routing-notifications-to-combine-subscribers.md)

## Discussion

Combine’s [`filter(_:)`](filter(__)~1c174b.md) operator performs an operation similar to that of [`filter(_:)`](../../swift/sequence/filter(__)-8li9y~dbd2e0.md) in the Swift Standard Library: it uses a closure to test each element to determine whether to republish the element to the downstream subscriber.

The following example, uses a filter operation that receives an `Int` and only republishes a value if it’s even.

```swift
let numbers: [Int] = [1, 2, 3, 4, 5]
cancellable = numbers.publisher
    .filter { $0 % 2 == 0 }
    .sink { print("\($0)", terminator: " ") }

// Prints: "2 4"
```

## See Also

### Filtering elements

- [`tryFilter(_:)`](tryfilter(__)~02570b.md) — Republishes all elements that match a provided error-throwing closure.
- [`compactMap(_:)`](compactmap(__)~a27cf7.md) — Calls a closure with each received element and publishes any returned optional that has a value.
- [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) — Calls an error-throwing closure with each received element and publishes any returned optional that has a value.
- [`removeDuplicates()`](removeduplicates().md) — Publishes only elements that don’t match the previous element.
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided closure.
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md) — Replaces an empty stream with the provided element.
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md) — Replaces any errors in the stream with the provided element.
