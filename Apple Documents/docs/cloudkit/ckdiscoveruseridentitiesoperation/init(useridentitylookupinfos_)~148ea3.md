---
title: "init(userIdentityLookupInfos:)"
path: /documentation/cloudkit/ckdiscoveruseridentitiesoperation/init(useridentitylookupinfos:)
url: https://developer.apple.com/documentation/cloudkit/ckdiscoveruseridentitiesoperation/init(useridentitylookupinfos:)
kind: init
module: CloudKit
platforms: "iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), tvOS 10.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# init(userIdentityLookupInfos:)

*Initializer*

Creates an operation for discovering the user identities of the specified lookup infos.

**Availability:** iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), tvOS 10.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
convenience init(userIdentityLookupInfos: [CKUserIdentity.LookupInfo])
```

## Parameters

- `userIdentityLookupInfos`: An array that contains instances of [`CKUserIdentity.LookupInfo`](../ckuseridentity/lookupinfo-swift.class.md). CloudKit uses this parameter as the default value for the [`userIdentityLookupInfos`](useridentitylookupinfos.md) property. If you specify `nil`, you must assign a value to that property before you execute the operation.

## Discussion

After you create the operation, assign a handler to [`discoverUserIdentitiesCompletionBlock`](discoveruseridentitiescompletionblock.md) so that you can process the search results.

## See Also

### Creating an Operation

- [`init()`](init().md) — Creates an operation for discovering user identities. *(deprecated)*
