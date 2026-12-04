---
title: "default()"
path: /documentation/foundation/distributednotificationcenter/default()
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/default()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# default()

*Type Method*

Returns the default distributed notification center, representing the local notification center for the computer.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func `default`() -> DistributedNotificationCenter
```

## Return Value

Default distributed notification center for the computer.

## Discussion

This method calls [`forType(_:)`](fortype(__)~6b7c3d.md) with an argument of `NSLocalNotificationCenterType`.

## See Also

### Related Documentation

- [Notification Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Notifications/Introduction/introNotifications.html#//apple_ref/doc/uid/10000043i)

### Getting Distributed Notification Centers

- [`forType(_:)`](fortype(__)~6b7c3d.md) — Returns the distributed notification center for a particular notification center type.
