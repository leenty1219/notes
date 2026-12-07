---
title: "init(name:object:)"
path: /documentation/foundation/nsnotification/init(name:object:)
url: https://developer.apple.com/documentation/foundation/nsnotification/init(name:object:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(name:object:)

*Initializer*

Returns a new notification object with a specified name and object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(name aName: NSNotification.Name, object anObject: Any?)
```

## Parameters

- `aName`: The name for the new notification. May not be `nil`.
- `anObject`: The object for the new notification.

## See Also

### Related Documentation

- [`post(name:object:)`](../notificationcenter/post(name_object_)~cae4a8.md) — Creates a notification with a given name and sender and posts it to the notification center.
- [Notification Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Notifications/Introduction/introNotifications.html#//apple_ref/doc/uid/10000043i)

### Creating Notifications

- [`init(coder:)`](init(coder_)~4dd5ba.md) — Initializes a notification with the data from an unarchiver.
- [`init(name:object:userInfo:)`](init(name_object_userinfo_)~961444.md) — Initializes a notification with a specified name, object, and user information.
- [`NSNotification.Name`](name-swift.struct.md) — A structure that defines the name of a notification.
