---
title: "userIdentities(forEmailAddresses:)"
path: /documentation/cloudkit/ckcontainer/useridentities(foremailaddresses:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/useridentities(foremailaddresses:)
kind: method
module: CloudKit
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS, watchOS 8.0+ (deprecated 10.0)"
---

# userIdentities(forEmailAddresses:)

*Instance Method*

Fetches the user identities for the specified email addresses and returns them to an awaiting caller.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS, watchOS 8.0+ (deprecated 10.0)

```swift
func userIdentities(forEmailAddresses emails: [String]) async throws -> [String : CKUserIdentity]
```

## Parameters

- `emails`: The users’ email addresses.

## Return Value

A [`Result`](../../swift/result.md) that contains either a dictionary of user identities, or an error that describes why CloudKit can’t discover the email addresses.

In the successful case, the dictionary uses the email addresses you specify in `emails` as its keys. Only successfully discovered user identities are present in this dictionary.

## Discussion

Use this method to retrieve the identities of users who the current user knows. The users you’re searching for must meet the following criteria:

- The user has run the app.
- The user grants the [`userDiscoverability`](applicationpermissions/userdiscoverability.md) permission for the container.

This method searches for users asynchronously and with a low priority. If you want the task to execute the request with a higher priority, create an instance of [`CKDiscoverUserIdentitiesOperation`](../ckdiscoveruseridentitiesoperation.md) and configure it to use the necessary priority.
