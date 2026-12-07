---
title: "CKShare.ParticipantPermission"
path: /documentation/cloudkit/ckshare/participantpermission
url: https://developer.apple.com/documentation/cloudkit/ckshare/participantpermission
kind: enum
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKShare.ParticipantPermission

*Enumeration*

Constants that represent the permissions to grant to a share participant.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum ParticipantPermission
```

## Topics

### Permissions

- [`CKShare.ParticipantPermission.none`](participantpermission/none.md) — The participant doesn’t have any permissions for the share.
- [`CKShare.ParticipantPermission.readOnly`](participantpermission/readonly.md) — The participant has read-only permissions for the share.
- [`CKShare.ParticipantPermission.readWrite`](participantpermission/readwrite.md) — The participant has read-and-write permissions for the share.
- [`CKShare.ParticipantPermission.unknown`](participantpermission/unknown.md) — The participant’s permissions are unknown.

### Initializers

- [`init(rawValue:)`](participantpermission/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing the Participant’s Capabilites

- [`permission`](participant/permission-swift.property.md) — The participant’s permission level for the share.
- [`CKShare.Participant.Permission`](participant/permission-swift.typealias.md) — A type that represents the permissions for a participant.
- [`role`](participant/role-swift.property.md) — The participant’s role for the share.
- [`CKShare.Participant.Role`](participant/role-swift.typealias.md) — A type that represents the role for a participant.
- [`CKShare.ParticipantRole`](participantrole.md) — Constants that represent the role of a share’s participant.
