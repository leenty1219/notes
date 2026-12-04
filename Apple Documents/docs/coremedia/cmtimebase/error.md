---
title: "CMTimebase.Error"
path: /documentation/coremedia/cmtimebase/error
url: https://developer.apple.com/documentation/coremedia/cmtimebase/error
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebase.Error

*Structure*

Constants that describe timebase errors.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Error
```

## Topics

### Constants

- [`allocationFailed`](error/allocationfailed.md) — A timebase error that indicates the memory allocation fails.
- [`invalidParameter`](error/invalidparameter.md) — A timebase error that indicates a parameter isn’t valid.
- [`missingRequiredParameter`](error/missingrequiredparameter.md) — A timebase error that indicates a missing parameter.
- [`readOnly`](error/readonly.md) — A timebase error that indicates the system attempts to modify a read-only timebase.
- [`timerIntervalTooShort`](error/timerintervaltooshort.md) — A timebase error that indicates the time interval is too short.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`CMTimebase.NotificationKey`](notificationkey.md) — Constants that describe notification keys.
- [`typeID`](typeid.md) — A Core Foundation type identifier that represents a timebase object.
