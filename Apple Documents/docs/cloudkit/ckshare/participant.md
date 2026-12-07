---
title: "CKShare.Participant"
path: /documentation/cloudkit/ckshare/participant
url: https://developer.apple.com/documentation/cloudkit/ckshare/participant
kind: class
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKShare.Participant

*Class*

An object that describes a user’s participation in a share.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class Participant
```

## Overview

Participants are a key element of sharing in CloudKit. A participant provides information about an iCloud user and their participation in a share, including their identity, acceptance status, permissions, and role.

The acceptance status determines the participant’s visibility of the shared records. Statuses are: `pending`, `accepted`, `removed`, and `unknown`. If the status is `pending`, use [`CKAcceptSharesOperation`](../ckacceptsharesoperation.md) to accept the share. Upon acceptance, CloudKit makes the shared records available in the participant’s shared database. The records remain accessible for as long as the participant’s status is `accepted`.

You don’t create participants. Use the share’s [`participants`](participants.md) property to access its existing participants. Use [`UICloudSharingController`](../../uikit/uicloudsharingcontroller.md) to manage the share’s participants and their permissions. Alternatively, you can generate participants using [`CKFetchShareParticipantsOperation`](../ckfetchshareparticipantsoperation.md). Participants must have an active iCloud account.

Anyone with the URL of a public share can become a participant in that share. Participants of a public share assume the `publicUser` role. For private shares, the owner manages the participants. An owner is any participant with the `owner` role. A participant of a private share can’t accept the share unless the owner adds them first. Private share participants assume the `privateUser` role. CloudKit removes any pending participants if the owner changes the share’s [`publicPermission`](publicpermission.md). CloudKit removes all participants if the new permission is `none`.

Participants with write permissions can modify or delete any record that you include in the share. However, only the owner can delete a shared hierarchy’s root record. If a participant attempts to delete the share, CloudKit removes the participant. The share remains active for all other participants.

## Topics

### Accessing the Participant’s Status

- [`acceptanceStatus`](participant/acceptancestatus-swift.property.md) — The current state of the user’s acceptance of the share.
- [`CKShare.Participant.AcceptanceStatus`](participant/acceptancestatus-swift.typealias.md) — A type that represents the acceptance status of the participant.
- [`CKShare.ParticipantAcceptanceStatus`](participantacceptancestatus.md) — Constants that represent the status of a participant.

### Accessing the Participant’s Identity

- [`userIdentity`](participant/useridentity.md) — The identity of the participant.

### Managing the Participant’s Capabilites

- [`permission`](participant/permission-swift.property.md) — The participant’s permission level for the share.
- [`CKShare.Participant.Permission`](participant/permission-swift.typealias.md) — A type that represents the permissions for a participant.
- [`CKShare.ParticipantPermission`](participantpermission.md) — Constants that represent the permissions to grant to a share participant.
- [`role`](participant/role-swift.property.md) — The participant’s role for the share.
- [`CKShare.Participant.Role`](participant/role-swift.typealias.md) — A type that represents the role for a participant.
- [`CKShare.ParticipantRole`](participantrole.md) — Constants that represent the role of a share’s participant.

### Deprecated

- [Deprecated Symbols](../participant-deprecated-symbols.md) — Review unsupported symbols and their replacements.

### Initializers

- [`init(coder:)`](participant/init(coder_)~4dd5ba.md)

### Instance Properties

- [`dateAddedToShare`](participant/dateaddedtoshare.md) — The date and time when an originator or administrator added this participant to the share.
- [`isApprovedRequester`](participant/isapprovedrequester.md) — Indicates whether the participant was originally a requester that an originator or administrator approved to join the share.
- [`participantID`](participant/participantid.md)

### Instance Methods

- [`isEqual(_:)`](participant/isequal(__)~bb77a6.md) — Compares two `CKShareParticipant` objects for person identity equality.

### Type Aliases

- [`CKShare.Participant.ID`](participant/id.md)

### Type Methods

- [`oneTimeURLParticipant()`](participant/onetimeurlparticipant().md) — Generate a unique URL for inviting a participant without knowing their handle

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Participants

- [`CKFetchShareParticipantsOperation`](../ckfetchshareparticipantsoperation.md) — An operation that converts user identities into share participants.
