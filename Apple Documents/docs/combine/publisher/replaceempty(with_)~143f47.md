---
title: "replaceEmpty(with:)"
path: /documentation/combine/publisher/replaceempty(with:)
url: https://developer.apple.com/documentation/combine/publisher/replaceempty(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# replaceEmpty(with:)

*Instance Method*

Replaces an empty stream with the provided element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func replaceEmpty(with output: Self.Output) -> Publishers.ReplaceEmpty<Self>
```

## Parameters

- `output`: An element to emit when the upstream publisher finishes without emitting any elements.

## Return Value

A publisher that replaces an empty stream with the provided output element.

## Discussion

Use [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md) to provide a replacement element if the upstream publisher finishes without producing any elements.

In the example below, the empty `Double` array publisher doesn’t produce any elements, so [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md) publishes `Double.nan` and finishes normally.

```swift
let numbers: [Double] = []
cancellable = numbers.publisher
    .replaceEmpty(with: Double.nan)
    .sink { print("\($0)", terminator: " ") }

// Prints "(nan)".
```

Conversely, providing a non-empty publisher publishes all elements and the publisher then terminates normally:

```swift
let otherNumbers: [Double] = [1.0, 2.0, 3.0]
cancellable2 = otherNumbers.publisher
    .replaceEmpty(with: Double.nan)
    .sink { print("\($0)", terminator: " ") }

// Prints: 1.0 2.0 3.0
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md) — Republishes all elements that match a provided closure.
- [`tryFilter(_:)`](tryfilter(__)~02570b.md) — Republishes all elements that match a provided error-throwing closure.
- [`compactMap(_:)`](compactmap(__)~a27cf7.md) — Calls a closure with each received element and publishes any returned optional that has a value.
- [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) — Calls an error-throwing closure with each received element and publishes any returned optional that has a value.
- [`removeDuplicates()`](removeduplicates().md) — Publishes only elements that don’t match the previous element.
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided closure.
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md) — Replaces any errors in the stream with the provided element.
