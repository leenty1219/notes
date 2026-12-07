---
title: "hasiCloudAccount"
path: /documentation/cloudkit/ckuseridentity/hasicloudaccount
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/hasicloudaccount
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# hasiCloudAccount

*Instance Property*

A Boolean value that indicates whether the user has an iCloud account.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var hasiCloudAccount: Bool { get }
```

## Discussion

`true` if the user identity has an iCloud account; otherwise, `false`.

## See Also

### Accessing iCloud Information

- [`lookupInfo`](lookupinfo-swift.property.md) — The lookup info for retrieving the user identity.
- [`CKUserIdentity.LookupInfo`](lookupinfo-swift.class.md) — The criteria to use when searching for discoverable iCloud users.
