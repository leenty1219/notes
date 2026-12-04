---
title: "discoverUserIdentity(withUserRecordID:completionHandler:)"
path: /documentation/cloudkit/ckcontainer/discoveruseridentity(withuserrecordid:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/discoveruseridentity(withuserrecordid:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), tvOS 10.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# discoverUserIdentity(withUserRecordID:completionHandler:)

*Instance Method*

Fetches the user identity for the specified user record ID.

**Availability:** iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), tvOS 10.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
func discoverUserIdentity(withUserRecordID userRecordID: CKRecord.ID, completionHandler: @escaping @Sendable (CKUserIdentity?, (any Error)?) -> Void)
```

## Parameters

- `userRecordID`: The user record’s ID.
- `completionHandler`: The handler to execute with the fetch results.

## Discussion

This closure doesn’t return a value and takes the following parameters:

- The user identity for the user record ID, or `nil` if CloudKit can’t find an identity.
- An error if a problem occurs, or `nil` if CloudKit successfully fetches a user identity.

Use this method to retrieve the identity of a user who you already have a user record ID for. The user you’re searching for must meet the following criteria:

- The user has run the app.
- The user grants the [`userDiscoverability`](applicationpermissions/userdiscoverability.md) permission for the container.

This method searches for the user asynchronously and with a low priority. If you want the task to execute the request with a higher priority, create an instance of [`CKDiscoverUserIdentitiesOperation`](../ckdiscoveruseridentitiesoperation.md) and configure it to use the necessary priority.

## See Also

### Discovering User Records

- [`discoverAllIdentities(completionHandler:)`](discoverallidentities(completionhandler_)~18dd0e.md) — Fetches all user identities that match entries in the user’s Contacts. *(deprecated)*
- [`discoverUserIdentity(withEmailAddress:completionHandler:)`](discoveruseridentity(withemailaddress_completionhandler_)~9bbf54.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`discoverUserIdentity(withPhoneNumber:completionHandler:)`](discoveruseridentity(withphonenumber_completionhandler_)~74ce77.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`fetchShareParticipant(withEmailAddress:completionHandler:)`](fetchshareparticipant(withemailaddress_completionhandler_)~7e910b.md) — Fetches the share participant with the specified email address.
- [`fetchShareParticipant(withPhoneNumber:completionHandler:)`](fetchshareparticipant(withphonenumber_completionhandler_)~cdd892.md) — Fetches the share participant with the specified phone number.
- [`fetchShareParticipant(withUserRecordID:completionHandler:)`](fetchshareparticipant(withuserrecordid_completionhandler_)~e2d65f.md) — Fetches the share participant with the specified user record ID.
- [`fetchUserRecordID(completionHandler:)`](fetchuserrecordid(completionhandler_)~3a94ed.md) — Fetches the user record ID of the current user.
- [`CKCurrentUserDefaultName`](../ckcurrentuserdefaultname.md) — A constant that provides the current user’s default name.
- [`CKOwnerDefaultName`](../ckownerdefaultname.md) — A constant that provides the default owner’s name. *(deprecated)*
