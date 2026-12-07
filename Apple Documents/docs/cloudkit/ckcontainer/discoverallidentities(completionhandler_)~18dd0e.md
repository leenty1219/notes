---
title: "discoverAllIdentities(completionHandler:)"
path: /documentation/cloudkit/ckcontainer/discoverallidentities(completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/discoverallidentities(completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# discoverAllIdentities(completionHandler:)

*Instance Method*

Fetches all user identities that match entries in the user’s Contacts.

**Availability:** iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
func discoverAllIdentities(completionHandler: @escaping @Sendable ([CKUserIdentity]?, (any Error)?) -> Void)
```

## Parameters

- `completionHandler`: The handler to execute with the fetch results.

## Discussion

The closure doesn’t return a value and takes the following parameters:

- The user identities that match entries in the user’s Contacts.
- An error if a problem occurs, or `nil` if the system successfully completes the request.

This method searches for the users asynchronously and with a low priority. If you want the task to execute with a higher priority, create an instance of [`CKDiscoverAllUserIdentitiesOperation`](../ckdiscoveralluseridentitiesoperation.md) and configure it to use the necessary priority.

## See Also

### Discovering User Records

- [`discoverUserIdentity(withEmailAddress:completionHandler:)`](discoveruseridentity(withemailaddress_completionhandler_)~9bbf54.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`discoverUserIdentity(withPhoneNumber:completionHandler:)`](discoveruseridentity(withphonenumber_completionhandler_)~74ce77.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`discoverUserIdentity(withUserRecordID:completionHandler:)`](discoveruseridentity(withuserrecordid_completionhandler_)~c8c040.md) — Fetches the user identity for the specified user record ID. *(deprecated)*
- [`fetchShareParticipant(withEmailAddress:completionHandler:)`](fetchshareparticipant(withemailaddress_completionhandler_)~7e910b.md) — Fetches the share participant with the specified email address.
- [`fetchShareParticipant(withPhoneNumber:completionHandler:)`](fetchshareparticipant(withphonenumber_completionhandler_)~cdd892.md) — Fetches the share participant with the specified phone number.
- [`fetchShareParticipant(withUserRecordID:completionHandler:)`](fetchshareparticipant(withuserrecordid_completionhandler_)~e2d65f.md) — Fetches the share participant with the specified user record ID.
- [`fetchUserRecordID(completionHandler:)`](fetchuserrecordid(completionhandler_)~3a94ed.md) — Fetches the user record ID of the current user.
- [`CKCurrentUserDefaultName`](../ckcurrentuserdefaultname.md) — A constant that provides the current user’s default name.
- [`CKOwnerDefaultName`](../ckownerdefaultname.md) — A constant that provides the default owner’s name. *(deprecated)*
