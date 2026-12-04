---
title: "CKUserIdentity.LookupInfo"
path: /documentation/cloudkit/ckuseridentity/lookupinfo-swift.class
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/lookupinfo-swift.class
kind: class
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKUserIdentity.LookupInfo

*Class*

The criteria to use when searching for discoverable iCloud users.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class LookupInfo
```

## Overview

Use this object when you want to discover the identities of your app’s users with [`CKDiscoverUserIdentitiesOperation`](../ckdiscoveruseridentitiesoperation.md), or to create a share’s participants with [`CKFetchShareParticipantsOperation`](../ckfetchshareparticipantsoperation.md).

You create individual instances by providing an email address, phone number, or user record ID. Alternatively, create an array of objects all at once by using one of the convenience methods, such as [`lookupInfos(withEmails:)`](lookupinfo-swift.class/lookupinfos(withemails_)~89a25f.md).

## Topics

### Creating a Lookup Info

- [`init(emailAddress:)`](lookupinfo-swift.class/init(emailaddress_)~3b764c.md) — Creates a lookup info for the specified email address.
- [`init(phoneNumber:)`](lookupinfo-swift.class/init(phonenumber_)~d70dfb.md) — Creates a lookup info for the specified phone number.
- [`init(userRecordID:)`](lookupinfo-swift.class/init(userrecordid_)~9d7220.md) — Creates a lookup info for the specified user record ID.

### Creating Multiple Lookup Infos

- [`lookupInfos(withEmails:)`](lookupinfo-swift.class/lookupinfos(withemails_)~89a25f.md) — Returns an array of lookup infos for the specified email addresses.
- [`lookupInfos(withPhoneNumbers:)`](lookupinfo-swift.class/lookupinfos(withphonenumbers_)~1e0d84.md) — Returns an array of lookup infos for the specified phone numbers.
- [`lookupInfos(with:)`](lookupinfo-swift.class/lookupinfos(with_)~36c566.md) — Returns an array of lookup infos for the specified user record IDs.

### Accessing the Criteria

- [`emailAddress`](lookupinfo-swift.class/emailaddress.md) — The user’s email address.
- [`phoneNumber`](lookupinfo-swift.class/phonenumber.md) — The user’s phone number.
- [`userRecordID`](lookupinfo-swift.class/userrecordid.md) — The ID of the user record.

### Initializers

- [`init(coder:)`](lookupinfo-swift.class/init(coder_)~4dd5ba.md)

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

### User discovery

- [`CKUserIdentity`](../ckuseridentity.md) — The identity of a user.
