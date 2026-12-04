---
title: "postNotificationName(_:object:userInfo:deliverImmediately:)"
path: /documentation/foundation/distributednotificationcenter/postnotificationname(_:object:userinfo:deliverimmediately:)
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/postnotificationname(_:object:userinfo:deliverimmediately:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# postNotificationName(_:object:userInfo:deliverImmediately:)

*Instance Method*

Creates a notification with information and an immediate-delivery specifier, and posts it to the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func postNotificationName(_ name: NSNotification.Name, object: String?, userInfo: [AnyHashable : Any]? = nil, deliverImmediately: Bool)
```

## Parameters

- `name`: Name of the notification to post. Must not be `nil`.
- `object`: Sender of the notification. May be `nil`.
- `userInfo`: Dictionary containing additional information. May be `nil`.

  > **Important**
>
>  Sandboxed apps can send notifications only if they do not contain a dictionary. If the sending application is in an App Sandbox, `userInfo` *must* be `nil`.
- `deliverImmediately`: Specifies when to deliver the notification. When [`false`](../../swift/false.md), the receiver delivers notifications to their observers according to the suspended-notification behavior specified in the corresponding dispatch table entry. When [`true`](../../swift/true.md), the receiver delivers the notification immediately to its observers.

## Discussion

This is the preferred method for posting notifications.

The `notificationInfo` dictionary is serialized as a property list, so it can be passed to another task. In the receiving task, it is deserialized back into a dictionary. This serialization imposes some restrictions on the objects that can be placed in the `notificationInfo` dictionary. See XML Property Lists for details.

## See Also

### Related Documentation

- [`unarchiveObject(with:)`](../nsunarchiver/unarchiveobject(with_)~18cc91.md) — Decodes and returns the object archived in a given `NSData` object. *(deprecated)*
- [`encodeRootObject(_:)`](../nsarchiver/encoderootobject(__)~7aa60e.md) — Archives a given object along with all the objects to which it is connected. *(deprecated)*

### Posting Notifications

- [`post(name:object:)`](post(name_object_)~cae4a8.md) — Creates a notification, and posts it to the receiver.
- [`post(name:object:userInfo:)`](post(name_object_userinfo_)~970875.md) — Creates a notification with information, and posts it to the receiver.
- [`postNotificationName(_:object:userInfo:options:)`](postnotificationname(__object_userinfo_options_)~893a5f.md) — Creates a notification with information, and posts it to the receiver.
