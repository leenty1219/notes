---
title: "post(name:object:userInfo:)"
path: /documentation/foundation/distributednotificationcenter/post(name:object:userinfo:)
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/post(name:object:userinfo:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# post(name:object:userInfo:)

*Instance Method*

Creates a notification with information, and posts it to the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func post(name aName: NSNotification.Name, object anObject: String?, userInfo aUserInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `aName`: Name of the notification to post. Must not be `nil`.
- `anObject`: Sender of the notification. May be `nil`.
- `aUserInfo`: Dictionary containing additional information. May be `nil`.

  > **Important**
>
>  Sandboxed apps can send notifications only if they do not contain a dictionary. If the sending application is in an App Sandbox, `notificationInfo` *must* be `nil`.

## Discussion

This method invokes [`postNotificationName(_:object:userInfo:deliverImmediately:)`](postnotificationname(__object_userinfo_deliverimmediately_)~fe3be2.md) with `deliverImmediately:NO`.

## See Also

### Posting Notifications

- [`post(name:object:)`](post(name_object_)~cae4a8.md) — Creates a notification, and posts it to the receiver.
- [`postNotificationName(_:object:userInfo:deliverImmediately:)`](postnotificationname(__object_userinfo_deliverimmediately_)~fe3be2.md) — Creates a notification with information and an immediate-delivery specifier, and posts it to the receiver.
- [`postNotificationName(_:object:userInfo:options:)`](postnotificationname(__object_userinfo_options_)~893a5f.md) — Creates a notification with information, and posts it to the receiver.
