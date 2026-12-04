---
title: "CKCurrentUserDefaultName"
path: /documentation/cloudkit/ckcurrentuserdefaultname
url: https://developer.apple.com/documentation/cloudkit/ckcurrentuserdefaultname
kind: var
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKCurrentUserDefaultName

*Global Variable*

A constant that provides the current user’s default name.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
let CKCurrentUserDefaultName: String
```

## See Also

### Discovering User Records

- [`discoverAllIdentities(completionHandler:)`](ckcontainer/discoverallidentities(completionhandler_)~18dd0e.md) — Fetches all user identities that match entries in the user’s Contacts. *(deprecated)*
- [`discoverUserIdentity(withEmailAddress:completionHandler:)`](ckcontainer/discoveruseridentity(withemailaddress_completionhandler_)~9bbf54.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`discoverUserIdentity(withPhoneNumber:completionHandler:)`](ckcontainer/discoveruseridentity(withphonenumber_completionhandler_)~74ce77.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`discoverUserIdentity(withUserRecordID:completionHandler:)`](ckcontainer/discoveruseridentity(withuserrecordid_completionhandler_)~c8c040.md) — Fetches the user identity for the specified user record ID. *(deprecated)*
- [`fetchShareParticipant(withEmailAddress:completionHandler:)`](ckcontainer/fetchshareparticipant(withemailaddress_completionhandler_)~7e910b.md) — Fetches the share participant with the specified email address.
- [`fetchShareParticipant(withPhoneNumber:completionHandler:)`](ckcontainer/fetchshareparticipant(withphonenumber_completionhandler_)~cdd892.md) — Fetches the share participant with the specified phone number.
- [`fetchShareParticipant(withUserRecordID:completionHandler:)`](ckcontainer/fetchshareparticipant(withuserrecordid_completionhandler_)~e2d65f.md) — Fetches the share participant with the specified user record ID.
- [`fetchUserRecordID(completionHandler:)`](ckcontainer/fetchuserrecordid(completionhandler_)~3a94ed.md) — Fetches the user record ID of the current user.
- [`CKOwnerDefaultName`](ckownerdefaultname.md) — A constant that provides the default owner’s name. *(deprecated)*
