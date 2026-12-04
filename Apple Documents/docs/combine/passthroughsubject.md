---
title: "PassthroughSubject"
path: /documentation/combine/passthroughsubject
url: https://developer.apple.com/documentation/combine/passthroughsubject
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# PassthroughSubject

*Class*

A subject that broadcasts elements to downstream subscribers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class PassthroughSubject<Output, Failure> where Failure : Error
```

## Mentioned in

- [Using Combine for Your App’s Asynchronous Code](using-combine-for-your-app-s-asynchronous-code.md)

## Overview

As a concrete implementation of [`Subject`](subject.md), the [`PassthroughSubject`](passthroughsubject.md) provides a convenient way to adapt existing imperative code to the Combine model.

Unlike [`CurrentValueSubject`](currentvaluesubject.md), a [`PassthroughSubject`](passthroughsubject.md) doesn’t have an initial value or a buffer of the most recently-published element. A [`PassthroughSubject`](passthroughsubject.md) drops values if there are no subscribers, or its current demand is zero.

## Topics

### Creating a passthrough subject

- [`init()`](passthroughsubject/init().md)

## Relationships

### Conforms To

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.
- [`Subject`](subject.md) — A publisher that exposes a method for outside callers to publish elements.

## See Also

### Subjects

- [`Subject`](subject.md) — A publisher that exposes a method for outside callers to publish elements.
- [`CurrentValueSubject`](currentvaluesubject.md) — A subject that wraps a single value and publishes a new element whenever the value changes.
