---
title: "removeDuplicates()"
path: /documentation/combine/publisher/removeduplicates()
url: https://developer.apple.com/documentation/combine/publisher/removeduplicates()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# removeDuplicates()

*Instance Method*

Publishes only elements that don’t match the previous element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func removeDuplicates() -> Publishers.RemoveDuplicates<Self>
```

## Return Value

A publisher that consumes — rather than publishes — duplicate elements.

## Discussion

Use [`removeDuplicates()`](removeduplicates().md) to remove repeating elements from an upstream publisher. This operator has a two-element memory: the operator uses the current and previously published elements as the basis for its comparison.

In the example below, [`removeDuplicates()`](removeduplicates().md) triggers on the doubled, tripled, and quadrupled occurrences of `1`, `3`, and `4` respectively. Because the two-element memory considers only the current element and the previous element, the operator prints the final `0` in the example data since its immediate predecessor is `4`.

```swift
let numbers = [0, 1, 2, 2, 3, 3, 3, 4, 4, 4, 4, 0]
cancellable = numbers.publisher
    .removeDuplicates()
    .sink { print("\($0)", terminator: " ") }

// Prints: "0 1 2 3 4 0"
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md) — Republishes all elements that match a provided closure.
- [`tryFilter(_:)`](tryfilter(__)~02570b.md) — Republishes all elements that match a provided error-throwing closure.
- [`compactMap(_:)`](compactmap(__)~a27cf7.md) — Calls a closure with each received element and publishes any returned optional that has a value.
- [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) — Calls an error-throwing closure with each received element and publishes any returned optional that has a value.
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided closure.
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md) — Replaces an empty stream with the provided element.
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md) — Replaces any errors in the stream with the provided element.
