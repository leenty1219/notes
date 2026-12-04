---
title: "CMFallDetectionEvent.UserResolution"
path: /documentation/coremotion/cmfalldetectionevent/userresolution
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionevent/userresolution
kind: enum
module: Core Motion
platforms: "watchOS 7.2+"
---

# CMFallDetectionEvent.UserResolution

*Enumeration*

User resolutions for fall detection events.

**Availability:** watchOS 7.2+

```swift
enum UserResolution
```

## Overview

The resolution of an event reflects the user’s action in response to the fall detection notification. For example, the user might tap a button to respond inside the notification, or press the digital crown to dismiss the notification.

## Topics

### Resolutions

- [`CMFallDetectionEvent.UserResolution.confirmed`](userresolution/confirmed.md) — The user confirmed the event.
- [`CMFallDetectionEvent.UserResolution.dismissed`](userresolution/dismissed.md) — The user dismissed the fall event alert, but didn’t explicitly confirm or reject the event.
- [`CMFallDetectionEvent.UserResolution.rejected`](userresolution/rejected.md) — The user rejected the fall event.
- [`CMFallDetectionEvent.UserResolution.unresponsive`](userresolution/unresponsive.md) — The user didn’t respond to the fall event and the system hasn’t detected recovery motions.

### Initializers

- [`init(rawValue:)`](userresolution/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Fall Data

- [`resolution`](resolution.md) — The event’s resolution.
