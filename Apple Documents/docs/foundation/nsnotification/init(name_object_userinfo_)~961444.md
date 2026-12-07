---
title: "init(name:object:userInfo:)"
path: /documentation/foundation/nsnotification/init(name:object:userinfo:)
url: https://developer.apple.com/documentation/foundation/nsnotification/init(name:object:userinfo:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(name:object:userInfo:)

*Initializer*

Initializes a notification with a specified name, object, and user information.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(name: NSNotification.Name, object: Any?, userInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `name`: The name for the new notification. May not be `nil`.
- `object`: The object for the new notification.
- `userInfo`: The user information dictionary for the new notification. May be `nil`.

## See Also

### Creating Notifications

- [`init(coder:)`](init(coder_)~4dd5ba.md) — Initializes a notification with the data from an unarchiver.
- [`init(name:object:)`](init(name_object_)~a7d30c.md) — Returns a new notification object with a specified name and object.
- [`NSNotification.Name`](name-swift.struct.md) — A structure that defines the name of a notification.
