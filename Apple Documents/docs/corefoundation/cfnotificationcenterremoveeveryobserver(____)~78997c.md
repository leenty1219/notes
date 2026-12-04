---
title: "CFNotificationCenterRemoveEveryObserver(_:_:)"
path: /documentation/corefoundation/cfnotificationcenterremoveeveryobserver(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnotificationcenterremoveeveryobserver(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationCenterRemoveEveryObserver(_:_:)

*Function*

Stops an observer from receiving any notifications from any object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNotificationCenterRemoveEveryObserver(_ center: CFNotificationCenter!, _ observer: UnsafeRawPointer!)
```

## Parameters

- `center`: The notification center from which to remove observers.
- `observer`: The observer. This value must not be `NULL`.

## Discussion

If you no longer want an observer to receive any notifications, perhaps because the observer is being deallocated, you can call this function to unregister the observer from all the notifications for which it had previously registered.

## See Also

### Adding and Removing Observers

- [`CFNotificationCenterAddObserver(_:_:_:_:_:_:)`](cfnotificationcenteraddobserver(____________)~254c57.md) — Registers an observer to receive notifications.
- [`CFNotificationCenterRemoveObserver(_:_:_:_:)`](cfnotificationcenterremoveobserver(________)~44a7c3.md) — Stops an observer from receiving certain notifications.
