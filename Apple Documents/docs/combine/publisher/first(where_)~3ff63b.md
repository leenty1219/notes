---
title: "first(where:)"
path: /documentation/combine/publisher/first(where:)
url: https://developer.apple.com/documentation/combine/publisher/first(where:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# first(where:)

*Instance Method*

Publishes the first element of a stream to satisfy a predicate closure, then finishes normally.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func first(where predicate: @escaping (Self.Output) -> Bool) -> Publishers.FirstWhere<Self>
```

## Parameters

- `predicate`: A closure that takes an element as a parameter and returns a Boolean value that indicates whether to publish the element.

## Return Value

A publisher that only publishes the first element of a stream that satisfies the predicate.

## Discussion

Use [`first(where:)`](first(where_)~3ff63b.md) to republish only the first element of a stream that satisfies a closure you specify. The publisher ignores all elements after the first element that satisfies the closure and finishes normally. If this publisher doesn’t receive any elements, it finishes without publishing.

In the example below, the provided closure causes the [`Publishers.FirstWhere`](../publishers/firstwhere.md) publisher to republish the first received element that’s greater than `0`, then finishes normally.

```swift
let numbers = (-10...10)
cancellable = numbers.publisher
    .first { $0 > 0 }
    .sink { print("\($0)") }

// Prints: "1"
```

## See Also

### Selecting specific elements

- [`first()`](first().md) — Publishes the first element of a stream, then finishes.
- [`tryFirst(where:)`](tryfirst(where_)~68d614.md) — Publishes the first element of a stream to satisfy a throwing predicate closure, then finishes normally.
- [`last()`](last().md) — Publishes the last element of a stream, after the stream finishes.
- [`last(where:)`](last(where_)~abb9e2.md) — Publishes the last element of a stream that satisfies a predicate closure, after upstream finishes.
- [`tryLast(where:)`](trylast(where_)~764777.md) — Publishes the last element of a stream that satisfies an error-throwing predicate closure, after the stream finishes.
- [`output(at:)`](output(at_)~3faadc.md) — Publishes a specific element, indicated by its index in the sequence of published elements.
- [`output(in:)`](output(in_)~4198fc.md) — Publishes elements specified by their range in the sequence of published elements.
