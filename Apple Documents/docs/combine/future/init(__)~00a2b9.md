---
title: "init(_:)"
path: /documentation/combine/future/init(_:)
url: https://developer.apple.com/documentation/combine/future/init(_:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Creates a publisher that invokes a promise closure when the publisher emits an element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(_ attemptToFulfill: @escaping (@escaping Future<Output, Failure>.Promise) -> Void)
```

## Parameters

- `attemptToFulfill`: A [`Future.Promise`](promise.md) that the publisher invokes when the publisher emits an element or terminates with an error.

## See Also

### Creating a future

- [`Future.Promise`](promise.md) — A type that represents a closure to invoke in the future, when an element or error is available.
