---
title: "CKShare"
path: /documentation/cloudkit/ckshare
url: https://developer.apple.com/documentation/cloudkit/ckshare
kind: class
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKShare

*Class*

A specialized record type that manages a collection of shared records.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class CKShare
```

## Overview

A share is a specialized record type that facilitates the sharing of one or more records with many participants. You store shareable records in a custom record zone in the user’s private database. As you create records in that zone, they become eligible for record zone sharing. If you want to share a specific hierarchy of related records, rather than the entire record zone, set each record’s [`parent`](ckrecord/parent.md) property to define the relationship with its parent. CloudKit infers the shared hierarchy using only the [`parent`](ckrecord/parent.md) property, and ignores any custom reference fields.

You create a share with either the ID of the record zone to share, or the root record, which defines the point in a record hierarchy where you want to start sharing. CloudKit shares all the records in the record zone, or every record in the hierarchy below the root. If you set the root record’s [`parent`](ckrecord/parent.md) property, CloudKit ignores it. A record can take part in only a single share. This applies to every record in the shared record zone or hierarchy. If a record is participating in another share, any attempt to save the share fails, and CloudKit returns an [`alreadyShared`](ckerror/alreadyshared.md) error.

Use [`CKModifyRecordsOperation`](ckmodifyrecordsoperation.md) to save the share to the server. The initial set of records the share includes must exist on the server or be part of the same save operation to succeed. CloudKit then updates the share’s [`url`](ckshare/url.md) property. Use [`UICloudSharingController`](../uikit/uicloudsharingcontroller.md) to present options to the user for sharing the URL. Otherwise, distribute the URL to any participants you add to the share. You can allow anyone with the URL to take part in the share by setting [`publicPermission`](ckshare/publicpermission.md) to a value more permissive than [`CKShare.ParticipantPermission.none`](ckshare/participantpermission/none.md).

> **Important**
>
> You must add the [`CKSharingSupported`](../bundleresources/information-property-list/cksharingsupported.md) key to your app’s `Info.plist` file with a value of `true`. This allows the system to launch your app when a user taps or clicks the URL.

After CloudKit saves the share, a participant can fetch its corresponding metadata, which includes a reference to the share, information about the user’s participation, and, for shared hierarchies, the root record’s record ID. Create an instance of [`CKFetchShareMetadataOperation`](ckfetchsharemetadataoperation.md) using the share’s URL and add it to the container’s queue to execute it. The operation returns an instance of [`CKShare.Metadata`](ckshare/metadata.md) for each URL you provide. This is only applicable if you manually process share acceptance. If a user receives the share URL and taps or clicks it, CloudKit automatically processes their participation.

To determine the configuration of a fetched share, inspect the [`recordName`](ckrecord/id/recordname.md) property of its [`recordID`](ckrecord/recordid.md). If the value is [`CKRecordNameZoneWideShare`](ckrecordnamezonewideshare.md), the share is managing a shared record zone; otherwise, it’s managing a shared record hierarchy.

```swift
let isZoneWide = (metadata.share.recordID.recordName == CKRecordNameZoneWideShare)
```

CloudKit limits the number of participants in a share to 100, and each participant must have an active iCloud account. You don’t create participants. Instead, use [`UICloudSharingController`](../uikit/uicloudsharingcontroller.md) to manage a share’s participants and their permissions. Alternatively, create an instance of [`CKUserIdentity.LookupInfo`](ckuseridentity/lookupinfo-swift.class.md) for each user. Provide the user’s email address or phone number, and use [`CKFetchShareParticipantsOperation`](ckfetchshareparticipantsoperation.md) to fetch the corresponding participants. CloudKit queries iCloud for corresponding accounts as part of the operation. If it doesn’t find an account, the server updates the participant’s [`userIdentity`](ckshare/participant/useridentity.md) to reflect that by setting the [`hasiCloudAccount`](ckuseridentity/hasicloudaccount.md) property to [`false`](../swift/false.md). CloudKit associates the participant with their iCloud account when they accept the share if they launch the process by tapping or clicking the share URL.

Participants with write permissions can modify or delete any record that you include in the share. However, only the owner can delete a shared hierarchy’s root record. If a participant attempts to delete the share, CloudKit removes the participant. The share remains active for all other participants. If the owner deletes a share that manages a record hierarchy, CloudKit sets the root record’s [`share`](ckrecord/share.md) property to `nil`. CloudKit deletes the share if the owner of the shared hierarchy deletes its root record.

You can customize the title and image the system displays when initiating a share or accepting an invitation to participate. You can also provide a custom UTI to indicate the content of the shared records. Use the keys that [`CKShare.SystemFieldKey`](ckshare/systemfieldkey.md) defines, as the following example shows:

```swift
let share = CKShare(rootRecord: album)

// Configure the share so the system displays the album's
// name and cover when the user initiates sharing or accepts
// an invitation to participate.
share[CKShare.SystemFieldKey.title] = album["name"]
if let cover = album["cover"] as? UIImage, let data = cover.pngData() {
    share[CKShare.SystemFieldKey.thumbnailImageData] = data
}
// Include a custom UTI that describes the share's content.
share[CKShare.SystemFieldKey.shareType] = "com.example.app.album"
```

## Topics

### Creating a Share

- [`init(coder:)`](ckshare/init(coder_)~4dd5ba.md) — Creates a share from a serialized instance.
- [`init(rootRecord:)`](ckshare/init(rootrecord_)~0e3884.md) — Creates a new share for the specified record.
- [`init(rootRecord:shareID:)`](ckshare/init(rootrecord_shareid_)~4d2a62.md) — Creates a new share for the specified record and record ID.
- [`init(recordZoneID:)`](ckshare/init(recordzoneid_)~53cbd1.md) — Creates a new share for the specified record zone.

### Accessing the Share’s Attributes

- [`owner`](ckshare/owner.md) — The participant that represents the share’s owner.
- [`currentUserParticipant`](ckshare/currentuserparticipant.md) — The participant that represents the current user.
- [`participants`](ckshare/participants.md) — An array that contains the share’s participants.
- [`url`](ckshare/url.md) — The Uniform Resource Locator (URL) for inviting participants to the share.

### Configuring the Share

- [`publicPermission`](ckshare/publicpermission.md) — The permission for anyone with access to the share’s URL.
- [`addParticipant(_:)`](ckshare/addparticipant(__)~3d0ecc.md) — Adds a participant to the share.
- [`removeParticipant(_:)`](ckshare/removeparticipant(__)~871271.md) — Removes a participant from the share.
- [`CKShare.Participant`](ckshare/participant.md) — An object that describes a user’s participation in a share.

### Accessing Metadata

- [`CKShare.Metadata`](ckshare/metadata.md) — An object that describes a shared record’s metadata.

### Subscripting

- [`CKShare.SystemFieldKey`](ckshare/systemfieldkey.md) — Constants that represent the system fields of a share.

### Classes

- [`CKShare.AccessRequester`](ckshare/accessrequester.md)
- [`CKShare.BlockedIdentity`](ckshare/blockedidentity.md)

### Initializers

- [`init(rootRecord:share:)`](ckshare/init(rootrecord_share_)~a0e78b.md)

### Instance Properties

- [`allowsAccessRequests`](ckshare/allowsaccessrequests.md) — Indicates whether uninvited users can request access to this share.
- [`blockedIdentities`](ckshare/blockedidentities.md) — A list of users blocked from requesting access to this share.
- [`requesters`](ckshare/requesters.md) — A list of all uninvited users who have requested access to this share.

### Instance Methods

- [`blockRequesters(_:)`](ckshare/blockrequesters(__)~1e4bb4.md) — Blocks specified users from requesting access to this share.
- [`denyRequesters(_:)`](ckshare/denyrequesters(__)~d4fce4.md) — Denies access requests from specified users.
- [`oneTimeURL(for:)`](ckshare/onetimeurl(for_)~3f3892.md)
- [`unblockIdentities(_:)`](ckshare/unblockidentities(__)~064e45.md) — Unblocks previously blocked users, allowing them to request access again.

## Relationships

### Inherits From

- [`CKRecord`](ckrecord.md) — A collection of key-value pairs that store your app’s data.

### Conforms To

- [`CKRecordKeyValueSetting`](ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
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
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Collaboration

- [Sharing CloudKit Data with Other iCloud Users](sharing-cloudkit-data-with-other-icloud-users.md) — Create and share private CloudKit data with other users by implementing the sharing UI.
- [Sharing Core Data objects between iCloud users](../coredata/sharing-core-data-objects-between-icloud-users.md) — Use Core Data and CloudKit to synchronize data between devices of an iCloud user and share data between different iCloud users.
- [`CKShareTransferRepresentation`](cksharetransferrepresentation.md) — A transfer representation the system uses to share an item.
- [`CKAllowedSharingOptions`](ckallowedsharingoptions.md) — An object that controls participant access and permission options.
- [`CKSystemSharingUIObserver`](cksystemsharinguiobserver.md) — An object the system uses to monitor changes in sharing.
- [`UICloudSharingController`](../uikit/uicloudsharingcontroller.md) — A view controller that presents standard screens for adding and removing people from a CloudKit share record.
- [`CKSharingSupported`](../bundleresources/information-property-list/cksharingsupported.md) — A Boolean value that indicates your app supports CloudKit Sharing.
