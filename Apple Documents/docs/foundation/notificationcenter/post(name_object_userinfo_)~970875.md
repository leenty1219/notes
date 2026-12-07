---
title: "post(name:object:userInfo:)"
path: /documentation/foundation/notificationcenter/post(name:object:userinfo:)
url: https://developer.apple.com/documentation/foundation/notificationcenter/post(name:object:userinfo:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# post(name:object:userInfo:)

*Instance Method*

Creates a notification with a given name, sender, and information and posts it to the notification center.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func post(name aName: NSNotification.Name, object anObject: Any?, userInfo aUserInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `aName`: The name of the notification.
- `anObject`: The object posting the notification.
- `aUserInfo`: A user info dictionary with optional information about the notification.

## See Also

### Posting notifications

- [`post(_:)`](post(__)-3x2st~2fd4ab.md) — Posts a given notification to the notification center.
- [`post(name:object:)`](post(name_object_)~cae4a8.md) — Creates a notification with a given name and sender and posts it to the notification center.
