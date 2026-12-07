---
title: "drop(while:)"
path: /documentation/combine/publisher/drop(while:)
url: https://developer.apple.com/documentation/combine/publisher/drop(while:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# drop(while:)

*Instance Method*

Omits elements from the upstream publisher until a given closure returns false, before republishing all remaining elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func drop(while predicate: @escaping (Self.Output) -> Bool) -> Publishers.DropWhile<Self>
```

## Parameters

- `predicate`: A closure that takes an element as a parameter and returns a Boolean value indicating whether to drop the element from the publisher’s output.

## Return Value

A publisher that skips over elements until the provided closure returns `false`.

## Discussion

Use [`drop(while:)`](drop(while_)~ca523a.md) to omit elements from an upstream publisher until the element received meets a condition you specify.

In the example below, the operator omits all elements in the stream until the first element arrives that’s a positive integer, after which the operator publishes all remaining elements:

```swift
let numbers = [-62, -1, 0, 10, 0, 22, 41, -1, 5]
cancellable = numbers.publisher
    .drop { $0 <= 0 }
    .sink { print("\($0)") }

// Prints: "10 0, 22 41 -1 5"
```

## See Also

### Applying sequence operations to elements

- [`drop(untilOutputFrom:)`](drop(untiloutputfrom_)~cdfc32.md) — Ignores elements from the upstream publisher until it receives an element from a second publisher.
- [`dropFirst(_:)`](dropfirst(__)~dcd204.md) — Omits the specified number of elements before republishing subsequent elements.
- [`tryDrop(while:)`](trydrop(while_)~01ec2c.md) — Omits elements from the upstream publisher until an error-throwing closure returns false, before republishing all remaining elements.
- [`append(_:)`](append(__)-1qb8d~85c567.md) — Appends a publisher’s output with the specified elements.
- [`append(_:)`](append(__)-69sdn~fc062b.md) — Appends a publisher’s output with the specified sequence.
- [`append(_:)`](append(__)-5yh02~64247c.md) — Appends the output of this publisher with the elements emitted by the given publisher.
- [`prepend(_:)`](prepend(__)-7wk5l~bd4c29.md) — Prefixes a publisher’s output with the specified values.
- [`prepend(_:)`](prepend(__)-v9sb~6368ab.md) — Prefixes a publisher’s output with the specified sequence.
- [`prepend(_:)`](prepend(__)-5dj9c~6d1a84.md) — Prefixes the output of this publisher with the elements emitted by the given publisher.
- [`prefix(_:)`](prefix(__)~0c90e3.md) — Republishes elements up to the specified maximum count.
- [`prefix(while:)`](prefix(while_)~c1b423.md) — Republishes elements while a predicate closure indicates publishing should continue.
- [`tryPrefix(while:)`](tryprefix(while_)~a1b000.md) — Republishes elements while an error-throwing predicate closure indicates publishing should continue.
- [`prefix(untilOutputFrom:)`](prefix(untiloutputfrom_)~422667.md) — Republishes elements until another publisher emits an element.
