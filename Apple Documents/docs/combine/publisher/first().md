---
title: "first()"
path: /documentation/combine/publisher/first()
url: https://developer.apple.com/documentation/combine/publisher/first()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# first()

*Instance Method*

Publishes the first element of a stream, then finishes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func first() -> Publishers.First<Self>
```

## Return Value

A publisher that only publishes the first element of a stream.

## Discussion

Use [`first()`](first().md) to publish just the first element from an upstream publisher, then finish normally. The [`first()`](first().md) operator requests [`unlimited`](../subscribers/demand/unlimited.md) from its upstream as soon as downstream requests at least one element. If the upstream completes before [`first()`](first().md) receives any elements, it completes without emitting any values.

In this example, the [`first()`](first().md) publisher republishes the first element received from the sequence publisher, `-10`, then finishes normally.

```swift
let numbers = (-10...10)
cancellable = numbers.publisher
    .first()
    .sink { print("\($0)") }

// Print: "-10"
```

## See Also

### Selecting specific elements

- [`first(where:)`](first(where_)~3ff63b.md) — Publishes the first element of a stream to satisfy a predicate closure, then finishes normally.
- [`tryFirst(where:)`](tryfirst(where_)~68d614.md) — Publishes the first element of a stream to satisfy a throwing predicate closure, then finishes normally.
- [`last()`](last().md) — Publishes the last element of a stream, after the stream finishes.
- [`last(where:)`](last(where_)~abb9e2.md) — Publishes the last element of a stream that satisfies a predicate closure, after upstream finishes.
- [`tryLast(where:)`](trylast(where_)~764777.md) — Publishes the last element of a stream that satisfies an error-throwing predicate closure, after the stream finishes.
- [`output(at:)`](output(at_)~3faadc.md) — Publishes a specific element, indicated by its index in the sequence of published elements.
- [`output(in:)`](output(in_)~4198fc.md) — Publishes elements specified by their range in the sequence of published elements.
