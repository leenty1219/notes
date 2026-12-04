---
title: "CKShare.Metadata"
path: /documentation/cloudkit/ckshare/metadata
url: https://developer.apple.com/documentation/cloudkit/ckshare/metadata
kind: class
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKShare.Metadata

*Class*

An object that describes a shared record’s metadata.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class Metadata
```

## Overview

A share’s metadata is an intermediary object that provides access to the share, its owner, and, for a shared record hierarchy, its root record. Metadata also includes details about the current user’s participation in the share.

You don’t create metadata. CloudKit provides it to your app when the user taps or clicks a share’s [`url`](url.md), such as in an email or a message. The method CloudKit calls varies by platform and app configuration, and includes the following:

- For a scene-based iOS app in a running or suspended state, CloudKit calls the [`windowScene(_:userDidAcceptCloudKitShareWith:)`](../../uikit/uiwindowscenedelegate/windowscene(__userdidacceptcloudkitsharewith_)~88ad52.md) method on your window scene delegate.
- For a scene-based iOS app that’s not running, the system launches your app in response to the tap or click, and calls the [`scene(_:willConnectTo:options:)`](../../uikit/uiscenedelegate/scene(__willconnectto_options_)~e6f393.md) method on your scene delegate. The `connectionOptions` parameter contains the metadata. Use its [`cloudKitShareMetadata`](../../uikit/uiscene/connectionoptions/cloudkitsharemetadata.md) property to access it.
- For an iOS app that doesn’t use scenes, CloudKit calls your app delegate’s [`application(_:userDidAcceptCloudKitShareWith:)`](../../uikit/uiapplicationdelegate/application(__userdidacceptcloudkitsharewith_)~71f1f8.md) method.
- For a macOS app, CloudKit calls your app delegate’s [`application(_:userDidAcceptCloudKitShareWith:)`](../../appkit/nsapplicationdelegate/application(__userdidacceptcloudkitsharewith_)~71f1f8.md) method.
- For a watchOS app, CloudKit calls the [`userDidAcceptCloudKitShare(with:)`](../../watchkit/wkextensiondelegate/userdidacceptcloudkitshare(with_)~d676e0.md) method on your watch extension delegate.

Respond by checking the [`participantStatus`](metadata/participantstatus.md) of the provided metadata. If the status is `pending`, use [`CKAcceptSharesOperation`](../ckacceptsharesoperation.md) to accept participation in the share. You can also fetch metadata independent of this flow using [`CKFetchShareMetadataOperation`](../ckfetchsharemetadataoperation.md).

For a shared record hierarchy, the [`hierarchicalRootRecordID`](metadata/hierarchicalrootrecordid.md) property contains the ID of the share’s root record. When using [`CKFetchShareMetadataOperation`](../ckfetchsharemetadataoperation.md) to fetch metadata, you can include the entire root record by setting the operation’s [`shouldFetchRootRecord`](../ckfetchsharemetadataoperation/shouldfetchrootrecord.md) property to [`true`](../../swift/true.md). CloudKit then populates the [`rootRecord`](metadata/rootrecord.md) property before it returns the metadata. You can further customize this behavior using the operation’s [`rootRecordDesiredKeys`](../ckfetchsharemetadataoperation/rootrecorddesiredkeys-3xrex.md) property to specify which fields to return. This functionality isn’t applicable for a shared record zone because, unlike a shared record hierarchy, it doesn’t have a nominated root record.

The participant properties provide the current user’s acceptance status, permissions, and role. Use these values to determine what functionality to provide to the user. For example, only display editing controls for accepted participants with `readWrite` permissions.

## Topics

### Accessing the Share

- [`share`](metadata/share.md) — The share that owns the metadata.
- [`containerIdentifier`](metadata/containeridentifier.md) — The ID of the share’s container.
- [`ownerIdentity`](metadata/owneridentity.md) — The identity of the share’s owner.

### Accessing the Root Record

- [`hierarchicalRootRecordID`](metadata/hierarchicalrootrecordid.md) — The record ID of the shared hierarchy’s root record.
- [`rootRecord`](metadata/rootrecord.md) — The share’s root record.
- [`rootRecordID`](metadata/rootrecordid.md) — The record ID of the share’s root record. *(deprecated)*

### Accessing the Participant’s Capabilities

- [`participantRole`](metadata/participantrole.md) — The share’s participant role for the user who retrieves the metadata.
- [`participantPermission`](metadata/participantpermission.md) — The share’s permissions for the user who retrieves the metadata.
- [`participantStatus`](metadata/participantstatus.md) — The share’s participation status for the user who retrieves the metadata.

### Initializers

- [`init(coder:)`](metadata/init(coder_)~4dd5ba.md)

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

### Share Requests

- [`CKFetchShareMetadataOperation`](../ckfetchsharemetadataoperation.md) — An operation that fetches metadata for one or more shares.
- [`CKAcceptSharesOperation`](../ckacceptsharesoperation.md) — An operation that confirms a user’s participation in a share.
