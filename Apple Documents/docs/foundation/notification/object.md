---
title: "object"
path: /documentation/foundation/notification/object
url: https://developer.apple.com/documentation/foundation/notification/object
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# object

*Instance Property*

An object that the poster wishes to send to observers.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var object: Any?
```

## Discussion

Typically this is the object that posted the notification.

## See Also

### Getting Notification Information

- [`name`](name-swift.property.md) — A tag identifying the notification.
- [`userInfo`](userinfo.md) — Storage for values or objects related to this notification.
