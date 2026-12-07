---
title: "userIdentityDiscoveredBlock"
path: /documentation/cloudkit/ckdiscoveralluseridentitiesoperation/useridentitydiscoveredblock
url: https://developer.apple.com/documentation/cloudkit/ckdiscoveralluseridentitiesoperation/useridentitydiscoveredblock
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# userIdentityDiscoveredBlock

*Instance Property*

The closure to execute for each user identity.

**Availability:** iOS 10.0+ (deprecated 17.0), iPadOS 10.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.12+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
var userIdentityDiscoveredBlock: ((CKUserIdentity) -> Void)? { get set }
```

## Discussion

The closure doesn’t return a value and takes the following parameter:

- The user identity that matches an entry in the device’s Contacts.

The operation executes this closure one or more times for each user identity it discovers. Each time the closure executes, it executes serially with respect to the other closures of the operation.

If you intend to use this closure to process results, set it before you execute the operation or add the operation to a queue.

## See Also

### Processing the Operation Results

- [`discoverAllUserIdentitiesCompletionBlock`](discoveralluseridentitiescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
