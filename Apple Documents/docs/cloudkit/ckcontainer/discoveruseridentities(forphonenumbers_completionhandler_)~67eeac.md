---
title: "discoverUserIdentities(forPhoneNumbers:completionHandler:)"
path: /documentation/cloudkit/ckcontainer/discoveruseridentities(forphonenumbers:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/discoveruseridentities(forphonenumbers:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS, watchOS 8.0+ (deprecated 10.0)"
---

# discoverUserIdentities(forPhoneNumbers:completionHandler:)

*Instance Method*

Fetches the user identities for the specified phone numbers.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS, watchOS 8.0+ (deprecated 10.0)

```swift
@preconcurrency func discoverUserIdentities(forPhoneNumbers phoneNumbers: [String], completionHandler: @escaping @Sendable (Result<[String : CKUserIdentity], any Error>) -> Void)
```

## Parameters

- `phoneNumbers`: The users’ phone numbers.
- `completionHandler`: The handler to execute with the fetch results.

## Discussion

This closure doesn’t return a value and takes the following parameters:

- A [`Result`](../../swift/result.md) that contains either a dictionary of user identities, or an error that describes why CloudKit can’t discover the phone numbers.

  In the successful case, the dictionary uses the phone numbers you specify in `phoneNumbers` as its keys. Only successfully discovered user identities are present in this dictionary.

Use this method to retrieve the identities of users who the current user knows. The users you’re searching for must meet the following criteria:

- The user has run the app.
- The user grants the [`userDiscoverability`](applicationpermissions/userdiscoverability.md) permission for the container.

This method searches for users asynchronously and with a low priority. If you want the task to execute the request with a higher priority, create an instance of [`CKDiscoverUserIdentitiesOperation`](../ckdiscoveruseridentitiesoperation.md) and configure it to use the necessary priority.
