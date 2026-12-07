---
title: "init(_:)"
path: /documentation/combine/anysubscriber/init(_:)-2dbfs
url: https://developer.apple.com/documentation/combine/anysubscriber/init(_:)-2dbfs
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Creates a type-erasing subscriber to wrap an existing subscriber.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<S>(_ s: S) where Input == S.Input, Failure == S.Failure, S : Subscriber
```

## Parameters

- `s`: The subscriber to type-erase.

## See Also

### Creating a type-erased subscriber

- [`init(_:)`](init(__)-3t3eh~fa0351.md) — Creates a type-erasing subscriber to wrap an existing subscriber.
- [`init(receiveSubscription:receiveValue:receiveCompletion:)`](init(receivesubscription_receivevalue_receivecompletion_)~dc64e5.md) — Creates a type-erasing subscriber that executes the provided closures.
