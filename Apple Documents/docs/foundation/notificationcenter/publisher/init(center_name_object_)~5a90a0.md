---
title: "init(center:name:object:)"
path: /documentation/foundation/notificationcenter/publisher/init(center:name:object:)
url: https://developer.apple.com/documentation/foundation/notificationcenter/publisher/init(center:name:object:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(center:name:object:)

*Initializer*

Creates a publisher that emits events when broadcasting notifications.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(center: NotificationCenter, name: Notification.Name, object: AnyObject? = nil)
```

## Parameters

- `center`: The notification center to publish notifications for.
- `name`: The name of the notification to publish.
- `object`: The object posting the named notfication. If `nil`, the publisher emits elements for any object producing a notification with the given name.
