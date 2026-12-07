---
title: "append(_:)"
path: /documentation/combine/publisher/append(_:)-69sdn
url: https://developer.apple.com/documentation/combine/publisher/append(_:)-69sdn
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# append(_:)

*Instance Method*

Appends a publisher’s output with the specified sequence.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func append<S>(_ elements: S) -> Publishers.Concatenate<Self, Publishers.Sequence<S, Self.Failure>> where S : Sequence, Self.Output == S.Element
```

## Parameters

- `elements`: A sequence of elements to publish after this publisher’s elements.

## Return Value

A publisher that appends the sequence of elements after this publisher’s elements.

## Discussion

Use [`append(_:)`](append(__)-69sdn~fc062b.md) to append a sequence to the end of a publisher’s output.

In the example below, the [`append(_:)`](append(__)-69sdn~fc062b.md) publisher republishes all elements from `groundTransport` until it finishes, then publishes the members of `airTransport`:

```swift
let groundTransport = ["car", "bus", "truck", "subway", "bicycle"]
let airTransport = ["parasail", "jet", "helicopter", "rocket"]
cancellable = groundTransport.publisher
    .append(airTransport)
    .sink { print("\($0)", terminator: " ") }

// Prints: "car bus truck subway bicycle parasail jet helicopter rocket"
```

## See Also

### Applying sequence operations to elements

- [`drop(untilOutputFrom:)`](drop(untiloutputfrom_)~cdfc32.md) — Ignores elements from the upstream publisher until it receives an element from a second publisher.
- [`dropFirst(_:)`](dropfirst(__)~dcd204.md) — Omits the specified number of elements before republishing subsequent elements.
- [`drop(while:)`](drop(while_)~ca523a.md) — Omits elements from the upstream publisher until a given closure returns false, before republishing all remaining elements.
- [`tryDrop(while:)`](trydrop(while_)~01ec2c.md) — Omits elements from the upstream publisher until an error-throwing closure returns false, before republishing all remaining elements.
- [`append(_:)`](append(__)-1qb8d~85c567.md) — Appends a publisher’s output with the specified elements.
- [`append(_:)`](append(__)-5yh02~64247c.md) — Appends the output of this publisher with the elements emitted by the given publisher.
- [`prepend(_:)`](prepend(__)-7wk5l~bd4c29.md) — Prefixes a publisher’s output with the specified values.
- [`prepend(_:)`](prepend(__)-v9sb~6368ab.md) — Prefixes a publisher’s output with the specified sequence.
- [`prepend(_:)`](prepend(__)-5dj9c~6d1a84.md) — Prefixes the output of this publisher with the elements emitted by the given publisher.
- [`prefix(_:)`](prefix(__)~0c90e3.md) — Republishes elements up to the specified maximum count.
- [`prefix(while:)`](prefix(while_)~c1b423.md) — Republishes elements while a predicate closure indicates publishing should continue.
- [`tryPrefix(while:)`](tryprefix(while_)~a1b000.md) — Republishes elements while an error-throwing predicate closure indicates publishing should continue.
- [`prefix(untilOutputFrom:)`](prefix(untiloutputfrom_)~422667.md) — Republishes elements until another publisher emits an element.
