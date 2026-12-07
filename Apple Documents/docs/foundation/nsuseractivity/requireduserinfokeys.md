---
title: "requiredUserInfoKeys"
path: /documentation/foundation/nsuseractivity/requireduserinfokeys
url: https://developer.apple.com/documentation/foundation/nsuseractivity/requireduserinfokeys
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# requiredUserInfoKeys

*Instance Property*

A set of keys that represent the minimal information about the activity that should be stored for later restoration.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var requiredUserInfoKeys: Set<String>? { get set }
```

## Mentioned in

- [Implementing Handoff in Your App](../implementing-handoff-in-your-app.md)

## Discussion

The keys come from the [`userInfo`](userinfo.md) property.

## See Also

### Specifying activity-related data

- [`userInfo`](userinfo.md) — A dictionary containing app-specific state information needed to continue an activity on another device.
- [`addUserInfoEntries(from:)`](adduserinfoentries(from_)~31cd92.md) — Adds the contents of the specified dictionary to the user info dictionary.
