---
title: "lookupInfo"
path: /documentation/cloudkit/ckuseridentity/lookupinfo-swift.property
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/lookupinfo-swift.property
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# lookupInfo

*Instance Property*

The lookup info for retrieving the user identity.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var lookupInfo: CKUserIdentity.LookupInfo? { get }
```

## Discussion

Use this property’s value to retrieve the user identity when using the [`CKDiscoverUserIdentitiesOperation`](../ckdiscoveruseridentitiesoperation.md) and [`CKFetchShareParticipantsOperation`](../ckfetchshareparticipantsoperation.md) operations.

## See Also

### Accessing iCloud Information

- [`hasiCloudAccount`](hasicloudaccount.md) — A Boolean value that indicates whether the user has an iCloud account.
- [`CKUserIdentity.LookupInfo`](lookupinfo-swift.class.md) — The criteria to use when searching for discoverable iCloud users.
