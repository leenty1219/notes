---
title: "fetchUserRecordID(completionHandler:)"
path: /documentation/cloudkit/ckcontainer/fetchuserrecordid(completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/fetchuserrecordid(completionhandler:)
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# fetchUserRecordID(completionHandler:)

*Instance Method*

Fetches the user record ID of the current user.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func fetchUserRecordID(completionHandler: @escaping @Sendable (CKRecord.ID?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func userRecordID() async throws -> CKRecord.ID
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: The handler to execute with the fetch results.

## Discussion

The closure doesn’t return a value and takes the following parameters:

- The user record ID, or `nil` if the user disables iCloud or the device doesn’t have an iCloud account.
- An error if a problem occurs, or `nil` if CloudKit successfully retrieves the user record ID.

CloudKit returns a [`CKError.Code.notAuthenticated`](../ckerror/code/notauthenticated.md) error when any of the following conditions are met:

- The device has an iCloud account but the user disables iCloud.
- The device has an iCloud account with restricted access.
- The device doesn’t have an iCloud account.

> **Note**
>
> At startup, fetching the user record ID may take longer while CloudKit makes the initial iCloud account request. After the initial fetch, accessing the ID generally takes less time.

## See Also

### Discovering User Records

- [`discoverAllIdentities(completionHandler:)`](discoverallidentities(completionhandler_)~18dd0e.md) — Fetches all user identities that match entries in the user’s Contacts. *(deprecated)*
- [`discoverUserIdentity(withEmailAddress:completionHandler:)`](discoveruseridentity(withemailaddress_completionhandler_)~9bbf54.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`discoverUserIdentity(withPhoneNumber:completionHandler:)`](discoveruseridentity(withphonenumber_completionhandler_)~74ce77.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`discoverUserIdentity(withUserRecordID:completionHandler:)`](discoveruseridentity(withuserrecordid_completionhandler_)~c8c040.md) — Fetches the user identity for the specified user record ID. *(deprecated)*
- [`fetchShareParticipant(withEmailAddress:completionHandler:)`](fetchshareparticipant(withemailaddress_completionhandler_)~7e910b.md) — Fetches the share participant with the specified email address.
- [`fetchShareParticipant(withPhoneNumber:completionHandler:)`](fetchshareparticipant(withphonenumber_completionhandler_)~cdd892.md) — Fetches the share participant with the specified phone number.
- [`fetchShareParticipant(withUserRecordID:completionHandler:)`](fetchshareparticipant(withuserrecordid_completionhandler_)~e2d65f.md) — Fetches the share participant with the specified user record ID.
- [`CKCurrentUserDefaultName`](../ckcurrentuserdefaultname.md) — A constant that provides the current user’s default name.
- [`CKOwnerDefaultName`](../ckownerdefaultname.md) — A constant that provides the default owner’s name. *(deprecated)*
