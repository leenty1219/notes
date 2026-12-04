---
title: "init(userRecordID:)"
path: /documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/init(userrecordid:)
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/init(userrecordid:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(userRecordID:)

*Initializer*

Creates a lookup info for the specified user record ID.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(userRecordID: CKRecord.ID)
```

## Parameters

- `userRecordID`: The user record ID for looking up the user identity.

## Discussion

After you create a lookup info, use the [`CKDiscoverUserIdentitiesOperation`](../../ckdiscoveruseridentitiesoperation.md) operation or the  [`CKFetchShareParticipantsOperation`](../../ckfetchshareparticipantsoperation.md) operation to retrieve the corresponding user identity.

## See Also

### Creating a Lookup Info

- [`init(emailAddress:)`](init(emailaddress_)~3b764c.md) — Creates a lookup info for the specified email address.
- [`init(phoneNumber:)`](init(phonenumber_)~d70dfb.md) — Creates a lookup info for the specified phone number.
