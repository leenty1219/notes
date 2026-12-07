---
title: "init(emailAddress:)"
path: /documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/init(emailaddress:)
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/init(emailaddress:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(emailAddress:)

*Initializer*

Creates a lookup info for the specified email address.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(emailAddress: String)
```

## Parameters

- `emailAddress`: The email address for looking up the user identity.

## Discussion

After you create a lookup info, use the [`CKDiscoverUserIdentitiesOperation`](../../ckdiscoveruseridentitiesoperation.md) operation or the  [`CKFetchShareParticipantsOperation`](../../ckfetchshareparticipantsoperation.md) operation to retrieve the corresponding user identity.

## See Also

### Creating a Lookup Info

- [`init(phoneNumber:)`](init(phonenumber_)~d70dfb.md) — Creates a lookup info for the specified phone number.
- [`init(userRecordID:)`](init(userrecordid_)~9d7220.md) — Creates a lookup info for the specified user record ID.
