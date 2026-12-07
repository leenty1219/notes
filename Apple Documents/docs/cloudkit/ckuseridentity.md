---
title: "CKUserIdentity"
path: /documentation/cloudkit/ckuseridentity
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity
kind: class
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKUserIdentity

*Class*

The identity of a user.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class CKUserIdentity
```

## Overview

A user identity provides identifiable data about an iCloud user, including their name, user record ID, and an email address or phone number. CloudKit retrieves this information from the user’s iCloud account. A user must give their consent to be discoverable before CloudKit can provide this data to your app. For more information, see [`requestApplicationPermission(_:completionHandler:)`](ckcontainer/requestapplicationpermission(__completionhandler_)~d7b73a.md).

You don’t create instances of this class. Instead, CloudKit provides them in certain contexts. A share’s owner has a user identity, as does each of its participants. When creating participants, CloudKit tries to find iCloud accounts it can use to populate their identities. If CloudKit doesn’t find an account, it sets the identity’s [`hasiCloudAccount`](ckuseridentity/hasicloudaccount.md) property to [`false`](../swift/false.md).

You can also discover the identities of your app’s users by executing one of the user discovery operations: [`CKDiscoverAllUserIdentitiesOperation`](ckdiscoveralluseridentitiesoperation.md) and [`CKDiscoverUserIdentitiesOperation`](ckdiscoveruseridentitiesoperation.md). Identities that CloudKit discovers using [`CKDiscoverAllUserIdentitiesOperation`](ckdiscoveralluseridentitiesoperation.md) correspond to entries in the device’s Contacts database. These identities contain the identifiers of their Contact records, which you can use to fetch those records from the Contacts database. For more information, see [`contactIdentifiers`](ckuseridentity/contactidentifiers.md).

## Topics

### Accessing iCloud Information

- [`hasiCloudAccount`](ckuseridentity/hasicloudaccount.md) — A Boolean value that indicates whether the user has an iCloud account.
- [`lookupInfo`](ckuseridentity/lookupinfo-swift.property.md) — The lookup info for retrieving the user identity.
- [`CKUserIdentity.LookupInfo`](ckuseridentity/lookupinfo-swift.class.md) — The criteria to use when searching for discoverable iCloud users.

### Accessing User Information

- [`userRecordID`](ckuseridentity/userrecordid.md) — The user record ID for the corresponding user record.
- [`contactIdentifiers`](ckuseridentity/contactidentifiers.md) — Identifiers that match contacts in the local Contacts database. *(deprecated)*
- [`nameComponents`](ckuseridentity/namecomponents.md) — The user’s name.

### Initializers

- [`init(coder:)`](ckuseridentity/init(coder_)~4dd5ba.md)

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

### User discovery

- [`CKUserIdentity.LookupInfo`](ckuseridentity/lookupinfo-swift.class.md) — The criteria to use when searching for discoverable iCloud users.
