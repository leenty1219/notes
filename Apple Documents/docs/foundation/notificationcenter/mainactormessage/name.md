---
title: "name"
path: /documentation/foundation/notificationcenter/mainactormessage/name
url: https://developer.apple.com/documentation/foundation/notificationcenter/mainactormessage/name
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# name

*Type Property*

A optional name corresponding to this type, used to interoperate with notification posters and observers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var name: Notification.Name { get }
```

## Default Implementations

### NotificationCenter.MainActorMessage Implementations

- [`name`](name-93lxz.md) — A optional name corresponding to this type, used to interoperate with notification posters and observers.

## See Also

### Declaring the message name and subject

- [`Subject`](subject.md) — A type which you can optionally post and observe along with this `MainActorMessage`.
