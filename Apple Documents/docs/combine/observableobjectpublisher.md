---
title: "ObservableObjectPublisher"
path: /documentation/combine/observableobjectpublisher
url: https://developer.apple.com/documentation/combine/observableobjectpublisher
kind: class
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ObservableObjectPublisher

*Class*

A publisher that publishes changes from observable objects.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class ObservableObjectPublisher
```

## Topics

### Creating an observable object publisher

- [`init()`](observableobjectpublisher/init().md) — Creates an observable object publisher instance.

### Delivering elements to subscribers

- [`send()`](observableobjectpublisher/send().md) — Sends the changed value to the downstream subscriber.

## Relationships

### Conforms To

- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Observable Objects

- [`ObservableObject`](observableobject.md) — A type of object with a publisher that emits before the object has changed.
