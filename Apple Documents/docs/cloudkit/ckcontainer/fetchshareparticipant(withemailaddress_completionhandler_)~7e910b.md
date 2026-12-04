---
title: "fetchShareParticipant(withEmailAddress:completionHandler:)"
path: /documentation/cloudkit/ckcontainer/fetchshareparticipant(withemailaddress:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/fetchshareparticipant(withemailaddress:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# fetchShareParticipant(withEmailAddress:completionHandler:)

*Instance Method*

Fetches the share participant with the specified email address.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func fetchShareParticipant(withEmailAddress emailAddress: String, completionHandler: @escaping @Sendable (CKShare.Participant?, (any Error)?) -> Void)
```

## Parameters

- `emailAddress`: The share participant’s email address.
- `completionHandler`: The handler to execute with the fetch results.

## Discussion

The closure doesn’t return a value and takes the following parameters:

- The share participant, or `nil` if CloudKit can’t find the participant.
- An error if a problem occurs, or `nil` if CloudKit successfully retrieves the participant.

CloudKit can translate any valid email address into a share participant.  If the email address doesn’t correspond to a known iCloud account, then at share-accept-time, CloudKit offers the accepting participant a vetting process. The accepting participant uses this vetting process to link the email address to an iCloud account.

This method searches for the share participant asynchronously and with a low priority. If you want the task to execute with a higher priority, create an instance of [`CKFetchShareParticipantsOperation`](../ckfetchshareparticipantsoperation.md) and configure it to use the necessary priority.

## See Also

### Discovering User Records

- [`discoverAllIdentities(completionHandler:)`](discoverallidentities(completionhandler_)~18dd0e.md) — Fetches all user identities that match entries in the user’s Contacts. *(deprecated)*
- [`discoverUserIdentity(withEmailAddress:completionHandler:)`](discoveruseridentity(withemailaddress_completionhandler_)~9bbf54.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`discoverUserIdentity(withPhoneNumber:completionHandler:)`](discoveruseridentity(withphonenumber_completionhandler_)~74ce77.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`discoverUserIdentity(withUserRecordID:completionHandler:)`](discoveruseridentity(withuserrecordid_completionhandler_)~c8c040.md) — Fetches the user identity for the specified user record ID. *(deprecated)*
- [`fetchShareParticipant(withPhoneNumber:completionHandler:)`](fetchshareparticipant(withphonenumber_completionhandler_)~cdd892.md) — Fetches the share participant with the specified phone number.
- [`fetchShareParticipant(withUserRecordID:completionHandler:)`](fetchshareparticipant(withuserrecordid_completionhandler_)~e2d65f.md) — Fetches the share participant with the specified user record ID.
- [`fetchUserRecordID(completionHandler:)`](fetchuserrecordid(completionhandler_)~3a94ed.md) — Fetches the user record ID of the current user.
- [`CKCurrentUserDefaultName`](../ckcurrentuserdefaultname.md) — A constant that provides the current user’s default name.
- [`CKOwnerDefaultName`](../ckownerdefaultname.md) — A constant that provides the default owner’s name. *(deprecated)*
