---
title: "CKShare.ParticipantAcceptanceStatus"
path: /documentation/cloudkit/ckshare/participantacceptancestatus
url: https://developer.apple.com/documentation/cloudkit/ckshare/participantacceptancestatus
kind: enum
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKShare.ParticipantAcceptanceStatus

*Enumeration*

Constants that represent the status of a participant.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum ParticipantAcceptanceStatus
```

## Topics

### Constants

- [`CKShare.ParticipantAcceptanceStatus.unknown`](participantacceptancestatus/unknown.md) — The participant’s status is unknown.
- [`CKShare.ParticipantAcceptanceStatus.pending`](participantacceptancestatus/pending.md) — The participant’s acceptance of the share request is pending.
- [`CKShare.ParticipantAcceptanceStatus.accepted`](participantacceptancestatus/accepted.md) — The participant accepted the share request.
- [`CKShare.ParticipantAcceptanceStatus.removed`](participantacceptancestatus/removed.md) — The system removed the participant from the share.

### Initializers

- [`init(rawValue:)`](participantacceptancestatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Participant’s Status

- [`acceptanceStatus`](participant/acceptancestatus-swift.property.md) — The current state of the user’s acceptance of the share.
- [`CKShare.Participant.AcceptanceStatus`](participant/acceptancestatus-swift.typealias.md) — A type that represents the acceptance status of the participant.
