---
title: "PKPushType"
path: /documentation/pushkit/pkpushtype
url: https://developer.apple.com/documentation/pushkit/pkpushtype
kind: struct
module: PushKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# PKPushType

*Structure*

Constants reflecting the push types you want to support.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
struct PKPushType
```

## Topics

### Notification Types

- [`complication`](pkpushtype/complication.md) — A push type for watchOS complications. *(deprecated)*
- [`fileProvider`](pkpushtype/fileprovider.md) — A push type for file provider updates.
- [`voIP`](pkpushtype/voip.md) — A push type for Voice-over-IP (VoIP) call invitations.

### Initializers

- [`init(rawValue:)`](pkpushtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Push Types

- [Responding to VoIP Notifications from PushKit](responding-to-voip-notifications-from-pushkit.md) — Receive incoming Voice-over-IP (VoIP) push notifications and use them to display the system call interface to the user.
