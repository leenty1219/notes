---
title: "CFNotificationCenterRemoveObserver(_:_:_:_:)"
path: /documentation/corefoundation/cfnotificationcenterremoveobserver(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnotificationcenterremoveobserver(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationCenterRemoveObserver(_:_:_:_:)

*Function*

Stops an observer from receiving certain notifications.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNotificationCenterRemoveObserver(_ center: CFNotificationCenter!, _ observer: UnsafeRawPointer!, _ name: CFNotificationName!, _ object: UnsafeRawPointer!)
```

## Parameters

- `center`: The notification center to modify.
- `observer`: The observer. This value must not be `NULL`.
- `name`: The name of the notification to stop observing. If `NULL`, `observer` stops receiving callbacks for all notifications posted by `object`.
- `object`: The object to stop observing. For distributed notifications, `object` must be a CFString object. If `NULL`, `observer` stops receiving callbacks for all objects posting notifications named `name`.

  If `center` is a Darwin notification center, this value is ignored.

## Discussion

If both `name` and `object` are `NULL`, this function unregisters `observer` from all the notifications for which it had previously registered with `center`.

## See Also

### Adding and Removing Observers

- [`CFNotificationCenterAddObserver(_:_:_:_:_:_:)`](cfnotificationcenteraddobserver(____________)~254c57.md) — Registers an observer to receive notifications.
- [`CFNotificationCenterRemoveEveryObserver(_:_:)`](cfnotificationcenterremoveeveryobserver(____)~78997c.md) — Stops an observer from receiving any notifications from any object.
