---
title: "notificationWithName:object:userInfo:"
path: /documentation/foundation/nsnotification/notificationwithname:object:userinfo:
url: https://developer.apple.com/documentation/foundation/nsnotification/notificationwithname:object:userinfo:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# notificationWithName:object:userInfo:

*Type Method*

Returns a notification object with a specified name, object, and user information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) notificationWithName:(NSNotificationName) aName object:(id) anObject userInfo:(NSDictionary *) aUserInfo;
```

## Parameters

- `aName`: The name for the new notification. May not be `nil`.
- `anObject`: The object for the new notification.
- `aUserInfo`: The user information dictionary for the new notification. May be `nil`.

## See Also

### Related Documentation

- [`post(name:object:userInfo:)`](../notificationcenter/post(name_object_userinfo_)~970875.md) — Creates a notification with a given name, sender, and information and posts it to the notification center.

### Creating Notifications

- [`init`](init.md) — Initializes an empty notification.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Initializes a notification with the data from an unarchiver.
- [`init(name:object:)`](init(name_object_)~a7d30c.md) — Returns a new notification object with a specified name and object.
- [`init(name:object:userInfo:)`](init(name_object_userinfo_)~961444.md) — Initializes a notification with a specified name, object, and user information.
- [`NSNotification.Name`](name-swift.struct.md) — A structure that defines the name of a notification.
