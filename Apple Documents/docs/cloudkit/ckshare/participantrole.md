---
title: "CKShare.ParticipantRole"
path: /documentation/cloudkit/ckshare/participantrole
url: https://developer.apple.com/documentation/cloudkit/ckshare/participantrole
kind: enum
module: CloudKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# CKShare.ParticipantRole

*Enumeration*

Constants that represent the role of a share’s participant.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
enum ParticipantRole
```

## Topics

### Roles

- [`CKShare.ParticipantRole.owner`](participantrole/owner.md) — The participant is the share’s owner.
- [`CKShare.ParticipantRole.privateUser`](participantrole/privateuser.md) — The participant has the private role.
- [`CKShare.ParticipantRole.publicUser`](participantrole/publicuser.md) — The participant has the public role.
- [`CKShare.ParticipantRole.unknown`](participantrole/unknown.md) — The participant’s role is unknown.

### Enumeration Cases

- [`CKShare.ParticipantRole.administrator`](participantrole/administrator.md) — The participant has the administrator role.

### Initializers

- [`init(rawValue:)`](participantrole/init(rawvalue_)~856649.md)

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
- [`CKShare.ParticipantPermission`](participantpermission.md) — Constants that represent the permissions to grant to a share participant.
- [`role`](participant/role-swift.property.md) — The participant’s role for the share.
- [`CKShare.Participant.Role`](participant/role-swift.typealias.md) — A type that represents the role for a participant.
