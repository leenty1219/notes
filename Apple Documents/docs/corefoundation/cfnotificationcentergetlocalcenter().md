---
title: "CFNotificationCenterGetLocalCenter()"
path: /documentation/corefoundation/cfnotificationcentergetlocalcenter()
url: https://developer.apple.com/documentation/corefoundation/cfnotificationcentergetlocalcenter()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationCenterGetLocalCenter()

*Function*

Returns the application’s local notification center.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNotificationCenterGetLocalCenter() -> CFNotificationCenter!
```

## Return Value

The application’s local notification center. An application has only one local notification center, so this function returns the same value each time it is called.

## See Also

### Accessing a Notification Center

- [`CFNotificationCenterGetDarwinNotifyCenter()`](cfnotificationcentergetdarwinnotifycenter().md) — Returns the application’s Darwin notification center.
- [`CFNotificationCenterGetDistributedCenter()`](cfnotificationcentergetdistributedcenter().md) — Returns the application’s distributed notification center.
