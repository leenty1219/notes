---
title: "allUserIdentitiesFromContacts()"
path: /documentation/cloudkit/ckcontainer/alluseridentitiesfromcontacts()
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/alluseridentitiesfromcontacts()
kind: method
module: CloudKit
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), visionOS, watchOS 8.0+ (deprecated 10.0)"
---

# allUserIdentitiesFromContacts()

*Instance Method*

Fetches all user identities that match entries in the user’s Contacts.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), visionOS, watchOS 8.0+ (deprecated 10.0)

```swift
func allUserIdentitiesFromContacts() async throws -> [CKUserIdentity]
```

## Return Value

The user identities that match entries in the user’s Contacts.

## Discussion

This method searches for the users asynchronously and with a low priority. If you want the task to execute with a higher priority, create an instance of [`CKDiscoverAllUserIdentitiesOperation`](../ckdiscoveralluseridentitiesoperation.md) and configure it to use the necessary priority.
