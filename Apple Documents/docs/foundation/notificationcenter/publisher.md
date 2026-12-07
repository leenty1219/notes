---
title: "NotificationCenter.Publisher"
path: /documentation/foundation/notificationcenter/publisher
url: https://developer.apple.com/documentation/foundation/notificationcenter/publisher
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NotificationCenter.Publisher

*Structure*

A publisher that emits elements when broadcasting notifications.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Publisher
```

## Topics

### Declaring Publisher Topography

- [`NotificationCenter.Publisher.Output`](publisher/output.md) — The kind of values published by this publisher.
- [`NotificationCenter.Publisher.Failure`](publisher/failure.md) — The kind of errors this publisher might publish.

### Creating a Notification Publisher

- [`init(center:name:object:)`](publisher/init(center_name_object_)~5a90a0.md) — Creates a publisher that emits events when broadcasting notifications.

### Inspecting Notification Center Properties

- [`center`](publisher/center.md) — The notification center this publisher uses as a source.
- [`name`](publisher/name.md) — The name of notifications published by this publisher.
- [`object`](publisher/object.md) — The object posting the named notfication.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../../combine/publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Receiving notifications as a Combine publisher

- [`publisher(for:object:)`](publisher(for_object_)~fb99ed.md) — Returns a publisher that emits events when broadcasting notifications.
