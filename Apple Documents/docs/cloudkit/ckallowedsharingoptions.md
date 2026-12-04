---
title: "CKAllowedSharingOptions"
path: /documentation/cloudkit/ckallowedsharingoptions
url: https://developer.apple.com/documentation/cloudkit/ckallowedsharingoptions
kind: class
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CKAllowedSharingOptions

*Class*

An object that controls participant access and permission options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class CKAllowedSharingOptions
```

## Overview

Register an instance of this class with an [`NSItemProvider`](../foundation/nsitemprovider.md) or when preparing a [`CKShareTransferRepresentation.ExportedShare`](cksharetransferrepresentation/exportedshare.md) before your app invokes the share sheet. The share sheet uses the registered `CKAllowedSharingOptions` object to let the user choose between the allowed options when sharing.

## Topics

### Creating sharing options

- [`init(allowedParticipantPermissionOptions:allowedParticipantAccessOptions:)`](ckallowedsharingoptions/init(allowedparticipantpermissionoptions_allowedparticipantaccessoptions_)~4a20f7.md) — Creates and initializes an allowed sharing options object.

### Using the standard options

- [`standard`](ckallowedsharingoptions/standard.md) — An object set to the most permissive sharing options.

### Configuring the options

- [`allowedParticipantAccessOptions`](ckallowedsharingoptions/allowedparticipantaccessoptions.md) — The permission option the system uses to control whether a user can share publicly or privately.
- [`allowedParticipantPermissionOptions`](ckallowedsharingoptions/allowedparticipantpermissionoptions.md) — The permission option the system uses to control whether a user can grant read-only or write access.
- [`CKSharingParticipantAccessOption`](cksharingparticipantaccessoption.md) — An object that controls participant access options.
- [`CKSharingParticipantPermissionOption`](cksharingparticipantpermissionoption.md) — An object that controls participant permission options.

### Initializers

- [`init(coder:)`](ckallowedsharingoptions/init(coder_)~4dd5ba.md)

### Instance Properties

- [`allowsAccessRequests`](ckallowedsharingoptions/allowsaccessrequests.md) — Default value is NO. If set, the system sharing UI allows the user to configure whether participants can request access to the share.
- [`allowsParticipantsToInviteOthers`](ckallowedsharingoptions/allowsparticipantstoinviteothers.md) — Default value is NO. If set, the system sharing UI allows the user to choose whether added participants can invite others to the share. CloudKit returns shares with [`CKShare.ParticipantRole.administrator`](ckshare/participantrole/admini...

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Collaboration

- [Sharing CloudKit Data with Other iCloud Users](sharing-cloudkit-data-with-other-icloud-users.md) — Create and share private CloudKit data with other users by implementing the sharing UI.
- [Sharing Core Data objects between iCloud users](../coredata/sharing-core-data-objects-between-icloud-users.md) — Use Core Data and CloudKit to synchronize data between devices of an iCloud user and share data between different iCloud users.
- [`CKShare`](ckshare.md) — A specialized record type that manages a collection of shared records.
- [`CKShareTransferRepresentation`](cksharetransferrepresentation.md) — A transfer representation the system uses to share an item.
- [`CKSystemSharingUIObserver`](cksystemsharinguiobserver.md) — An object the system uses to monitor changes in sharing.
- [`UICloudSharingController`](../uikit/uicloudsharingcontroller.md) — A view controller that presents standard screens for adding and removing people from a CloudKit share record.
- [`CKSharingSupported`](../bundleresources/information-property-list/cksharingsupported.md) — A Boolean value that indicates your app supports CloudKit Sharing.
