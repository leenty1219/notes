---
title: "value"
path: /documentation/combine/future/value-5iprp
url: https://developer.apple.com/documentation/combine/future/value-5iprp
kind: property
module: Combine
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# value

*Instance Property*

The published value of the future or an error, delivered asynchronously.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
final var value: Output { get async throws }
```

## Discussion

This property subscribes to the `Future` and delivers the value asynchronously when the `Future` publishes it. If the `Future` terminates with an error, the awaiting caller receives the error instead. Use this property when you want to the `async`-`await` syntax with a `Future` whose [`Failure`](../publisher/failure.md) type is not [`Never`](../../swift/never.md).

## See Also

### Accessing the value asynchronously

- [`value`](value-9iwjz.md) — The published value of the future, delivered asynchronously.
