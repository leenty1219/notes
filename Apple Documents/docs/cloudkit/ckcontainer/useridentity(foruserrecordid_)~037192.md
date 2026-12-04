---
title: "userIdentity(forUserRecordID:)"
path: /documentation/cloudkit/ckcontainer/useridentity(foruserrecordid:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/useridentity(foruserrecordid:)
kind: method
module: CloudKit
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS, watchOS 8.0+ (deprecated 10.0)"
---

# userIdentity(forUserRecordID:)

*Instance Method*

Fetches the user identity for the specified user record ID.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS, watchOS 8.0+ (deprecated 10.0)

```swift
func userIdentity(forUserRecordID userRecordID: CKRecord.ID) async throws -> CKUserIdentity?
```

## Parameters

- `userRecordID`: The user record’s ID.

## Return Value

The user identity for the user record ID.

## Discussion

Use this method to retrieve the identity of a user who you already have a user record ID for. The user you’re searching for must meet the following criteria:

- The user has run the app.
- The user grants the [`userDiscoverability`](applicationpermissions/userdiscoverability.md) permission for the container.

This method searches for the user asynchronously and with a low priority. If you want the task to execute the request with a higher priority, create an instance of [`CKDiscoverUserIdentitiesOperation`](../ckdiscoveruseridentitiesoperation.md) and configure it to use the necessary priority.
