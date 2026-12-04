---
title: "NSConnectionDidInitializeNotification"
path: /documentation/foundation/nsconnectiondidinitializenotification
url: https://developer.apple.com/documentation/foundation/nsconnectiondidinitializenotification
kind: var
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSConnectionDidInitializeNotification

*Global Variable*

Posted when an `NSConnection` object is initialized using [`initWithReceivePort:sendPort:`](nsconnection/initwithreceiveport_sendport_~898a80.md) (the designated initializer for `NSConnection`). The notification object is the `NSConnection` object. This notification does not contain a `userInfo` dictionary.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
extern NSString * const NSConnectionDidInitializeNotification;
```

## Discussion

## See Also

### Related Documentation

- [`initWithReceivePort:sendPort:`](nsconnection/initwithreceiveport_sendport_~898a80.md) — Returns an `NSConnection` object initialized with given send and receive ports. *(deprecated)*

### Notifications

- [`NSConnectionDidDieNotification`](nsconnectiondiddienotification.md) — Posted when an `NSConnection` object is deallocated or when it’s notified that its `NSPort` object has become invalid. The notification object is the `NSConnection` object. This notification does not contain a `userInfo` dictionary. *(deprecated)*
