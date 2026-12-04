---
title: "CMHeadphoneActivityManager.Status"
path: /documentation/coremotion/cmheadphoneactivitymanager/status
url: https://developer.apple.com/documentation/coremotion/cmheadphoneactivitymanager/status
kind: enum
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, watchOS 2.0+"
---

# CMHeadphoneActivityManager.Status

*Enumeration*

Headphone connection status updates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, watchOS 2.0+

```swift
enum Status
```

## Topics

### Enumeration Cases

- [`CMHeadphoneActivityManager.Status.connected`](status/connected.md) — A compatible set of headphones is connected.
- [`CMHeadphoneActivityManager.Status.disconnected`](status/disconnected.md) — The headphones disconnected.

### Initializers

- [`init(rawValue:)`](status/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`CMHeadphoneActivityManager.ActivityHandler`](activityhandler.md) — The type for a handler to be invoked when headphone motion activity data is available.
- [`CMHeadphoneActivityManager.StatusHandler`](statushandler.md) — The type for a handler to be invoked with status updates.
