---
title: "AnyPublisher"
path: /documentation/combine/anypublisher
url: https://developer.apple.com/documentation/combine/anypublisher
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AnyPublisher

*Structure*

A publisher that performs type erasure by wrapping another publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct AnyPublisher<Output, Failure> where Failure : Error
```

## Mentioned in

- [Using Combine for Your App’s Asynchronous Code](using-combine-for-your-app-s-asynchronous-code.md)

## Overview

[`AnyPublisher`](anypublisher.md) is a concrete implementation of [`Publisher`](publisher.md) that has no significant properties of its own, and passes through elements and completion values from its upstream publisher.

Use [`AnyPublisher`](anypublisher.md) to wrap a publisher whose type has details you don’t want to expose across API boundaries, such as different modules. Wrapping a [`Subject`](subject.md) with [`AnyPublisher`](anypublisher.md) also prevents callers from accessing its [`send(_:)`](subject/send(__)~7c4fd8.md) method. When you use type erasure this way, you can change the underlying publisher implementation over time without affecting existing clients.

You can use Combine’s [`eraseToAnyPublisher()`](publisher/erasetoanypublisher().md) operator to wrap a publisher with [`AnyPublisher`](anypublisher.md).

## Topics

### Creating a type-erased publisher

- [`init(_:)`](anypublisher/init(__)~00a2b9.md) — Creates a type-erasing publisher to wrap the provided publisher.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomPlaygroundDisplayConvertible`](../swift/customplaygrounddisplayconvertible.md) — A type that supplies a custom description for playground logging.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Publishers

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.
- [`Publishers`](publishers.md) — A namespace for types that serve as publishers.
- [`Published`](published.md) — A type that publishes a property marked with an attribute.
- [`Cancellable`](cancellable.md) — A protocol indicating that an activity or action supports cancellation.
- [`AnyCancellable`](anycancellable.md) — A type-erasing cancellable object that executes a provided closure when canceled.
