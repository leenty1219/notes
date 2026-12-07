---
title: "post(name:object:)"
path: /documentation/foundation/distributednotificationcenter/post(name:object:)
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/post(name:object:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# post(name:object:)

*Instance Method*

Creates a notification, and posts it to the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func post(name aName: NSNotification.Name, object anObject: String?)
```

## Parameters

- `aName`: Name of the notification to post. Must not be `nil`.
- `anObject`: Sender of the notification. May be `nil`.

## Discussion

This method invokes [`postNotificationName(_:object:userInfo:deliverImmediately:)`](postnotificationname(__object_userinfo_deliverimmediately_)~fe3be2.md) with `userInfo:nil deliverImmediately:NO`.

## See Also

### Posting Notifications

- [`post(name:object:userInfo:)`](post(name_object_userinfo_)~970875.md) — Creates a notification with information, and posts it to the receiver.
- [`postNotificationName(_:object:userInfo:deliverImmediately:)`](postnotificationname(__object_userinfo_deliverimmediately_)~fe3be2.md) — Creates a notification with information and an immediate-delivery specifier, and posts it to the receiver.
- [`postNotificationName(_:object:userInfo:options:)`](postnotificationname(__object_userinfo_options_)~893a5f.md) — Creates a notification with information, and posts it to the receiver.
