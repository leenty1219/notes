---
title: "Subject"
path: /documentation/combine/subject
url: https://developer.apple.com/documentation/combine/subject
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Subject

*Protocol*

A publisher that exposes a method for outside callers to publish elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol Subject<Output, Failure> : AnyObject, Publisher
```

## Mentioned in

- [Using Combine for Your App’s Asynchronous Code](using-combine-for-your-app-s-asynchronous-code.md)

## Overview

A subject is a publisher that you can use to ”inject” values into a stream, by calling its [`send(_:)`](subject/send(__)~7c4fd8.md) method. This can be useful for adapting existing imperative code to the Combine model.

## Topics

### Delivering elements to subscribers

- [`send(_:)`](subject/send(__)~7c4fd8.md) — Sends a value to the subscriber.
- [`send()`](subject/send().md) — Sends a void value to the subscriber.

### Delivering life cycle events to subscribers

- [`send(subscription:)`](subject/send(subscription_)~44b6c6.md) — Sends a subscription to the subscriber.
- [`send(completion:)`](subject/send(completion_)~649b9f.md) — Sends a completion signal to the subscriber.

## Relationships

### Inherits From

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.

### Conforming Types

- [`CurrentValueSubject`](currentvaluesubject.md) — A subject that wraps a single value and publishes a new element whenever the value changes.
- [`PassthroughSubject`](passthroughsubject.md) — A subject that broadcasts elements to downstream subscribers.

## See Also

### Subjects

- [`CurrentValueSubject`](currentvaluesubject.md) — A subject that wraps a single value and publishes a new element whenever the value changes.
- [`PassthroughSubject`](passthroughsubject.md) — A subject that broadcasts elements to downstream subscribers.
