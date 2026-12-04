---
title: "last()"
path: /documentation/combine/publisher/last()
url: https://developer.apple.com/documentation/combine/publisher/last()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# last()

*Instance Method*

Publishes the last element of a stream, after the stream finishes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func last() -> Publishers.Last<Self>
```

## Return Value

A publisher that only publishes the last element of a stream.

## Discussion

Use [`last()`](last().md) when you need to emit only the last element from an upstream publisher.

In the example below, the range publisher only emits the last element from the sequence publisher, `10`, then finishes normally.

```swift
let numbers = (-10...10)
cancellable = numbers.publisher
    .last()
    .sink { print("\($0)") }

// Prints: "10"
```

## See Also

### Selecting specific elements

- [`first()`](first().md) — Publishes the first element of a stream, then finishes.
- [`first(where:)`](first(where_)~3ff63b.md) — Publishes the first element of a stream to satisfy a predicate closure, then finishes normally.
- [`tryFirst(where:)`](tryfirst(where_)~68d614.md) — Publishes the first element of a stream to satisfy a throwing predicate closure, then finishes normally.
- [`last(where:)`](last(where_)~abb9e2.md) — Publishes the last element of a stream that satisfies a predicate closure, after upstream finishes.
- [`tryLast(where:)`](trylast(where_)~764777.md) — Publishes the last element of a stream that satisfies an error-throwing predicate closure, after the stream finishes.
- [`output(at:)`](output(at_)~3faadc.md) — Publishes a specific element, indicated by its index in the sequence of published elements.
- [`output(in:)`](output(in_)~4198fc.md) — Publishes elements specified by their range in the sequence of published elements.
