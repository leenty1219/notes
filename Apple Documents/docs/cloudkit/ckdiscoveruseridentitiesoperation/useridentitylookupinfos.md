---
title: "userIdentityLookupInfos"
path: /documentation/cloudkit/ckdiscoveruseridentitiesoperation/useridentitylookupinfos
url: https://developer.apple.com/documentation/cloudkit/ckdiscoveruseridentitiesoperation/useridentitylookupinfos
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), tvOS 10.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# userIdentityLookupInfos

*Instance Property*

The lookup info for discovering user identities.

**Availability:** iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), tvOS 10.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
var userIdentityLookupInfos: [CKUserIdentity.LookupInfo] { get set }
```

## Discussion

Use this property to view or change the lookup info that CloudKit uses to discover user identities. If you intend to modify this property’s value, do so before you execute the operation or submit it to a queue.
