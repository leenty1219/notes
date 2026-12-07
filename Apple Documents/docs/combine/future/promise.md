---
title: "Future.Promise"
path: /documentation/combine/future/promise
url: https://developer.apple.com/documentation/combine/future/promise
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Future.Promise

*Type Alias*

A type that represents a closure to invoke in the future, when an element or error is available.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Promise = (Result<Output, Failure>) -> Void
```

## Mentioned in

- [Using Combine for Your App’s Asynchronous Code](../using-combine-for-your-app-s-asynchronous-code.md)

## Discussion

The promise closure receives one parameter: a `Result` that contains either a single element published by a [`Future`](../future.md), or an error.

## See Also

### Creating a future

- [`init(_:)`](init(__)~00a2b9.md) — Creates a publisher that invokes a promise closure when the publisher emits an element.
