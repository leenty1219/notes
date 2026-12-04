---
title: "userInfo"
path: /documentation/foundation/nsuseractivity/userinfo
url: https://developer.apple.com/documentation/foundation/nsuseractivity/userinfo
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

A dictionary containing app-specific state information needed to continue an activity on another device.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [AnyHashable : Any]? { get set }
```

## Mentioned in

- [Implementing Handoff in Your App](../implementing-handoff-in-your-app.md)

## Discussion

Each key and value must be of the following types: [`NSArray`](../nsarray.md), [`NSData`](../nsdata.md), [`NSDate`](../nsdate.md), [`NSDictionary`](../nsdictionary.md), [`NSNull`](../nsnull.md), [`NSNumber`](../nsnumber.md), [`NSSet`](../nsset.md), [`NSString`](../nsstring.md), or [`NSURL`](../nsurl.md). The system may translate file scheme URLs that refer to iCloud documents to valid file URLs on a continuing device.

## See Also

### Specifying activity-related data

- [`addUserInfoEntries(from:)`](adduserinfoentries(from_)~31cd92.md) — Adds the contents of the specified dictionary to the user info dictionary.
- [`requiredUserInfoKeys`](requireduserinfokeys.md) — A set of keys that represent the minimal information about the activity that should be stored for later restoration.
