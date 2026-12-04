---
title: "forType(_:)"
path: /documentation/foundation/distributednotificationcenter/fortype(_:)
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/fortype(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# forType(_:)

*Type Method*

Returns the distributed notification center for a particular notification center type.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func forType(_ notificationCenterType: DistributedNotificationCenter.CenterType) -> DistributedNotificationCenter
```

## Parameters

- `notificationCenterType`: Notification center type being inquired about.

## Return Value

Distributed notification center for `notificationCenterType`.

## Discussion

Currently only one type, `NSLocalNotificationCenterType`, is supported.

## See Also

### Getting Distributed Notification Centers

- [`default()`](default().md) — Returns the default distributed notification center, representing the local notification center for the computer.
