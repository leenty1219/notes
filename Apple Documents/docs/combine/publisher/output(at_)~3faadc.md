---
title: "output(at:)"
path: /documentation/combine/publisher/output(at:)
url: https://developer.apple.com/documentation/combine/publisher/output(at:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# output(at:)

*Instance Method*

Publishes a specific element, indicated by its index in the sequence of published elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func output(at index: Int) -> Publishers.Output<Self>
```

## Parameters

- `index`: The index that indicates the element to publish.

## Return Value

A publisher that publishes a specific indexed element.

## Discussion

Use [`output(at:)`](output(at_)~3faadc.md) when you need to republish a specific element specified by its position in the stream. If the publisher completes normally or with an error before publishing the specified element, then the publisher doesn’t produce any elements.

In the example below, the array publisher emits the fifth element in the sequence of published elements:

```swift
let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
numbers.publisher
    .output(at: 5)
    .sink { print("\($0)") }

// Prints: "6"
```

## See Also

### Selecting specific elements

- [`first()`](first().md) — Publishes the first element of a stream, then finishes.
- [`first(where:)`](first(where_)~3ff63b.md) — Publishes the first element of a stream to satisfy a predicate closure, then finishes normally.
- [`tryFirst(where:)`](tryfirst(where_)~68d614.md) — Publishes the first element of a stream to satisfy a throwing predicate closure, then finishes normally.
- [`last()`](last().md) — Publishes the last element of a stream, after the stream finishes.
- [`last(where:)`](last(where_)~abb9e2.md) — Publishes the last element of a stream that satisfies a predicate closure, after upstream finishes.
- [`tryLast(where:)`](trylast(where_)~764777.md) — Publishes the last element of a stream that satisfies an error-throwing predicate closure, after the stream finishes.
- [`output(in:)`](output(in_)~4198fc.md) — Publishes elements specified by their range in the sequence of published elements.
