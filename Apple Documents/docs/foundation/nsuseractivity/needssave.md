---
title: "needsSave"
path: /documentation/foundation/nsuseractivity/needssave
url: https://developer.apple.com/documentation/foundation/nsuseractivity/needssave
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# needsSave

*Instance Property*

A Boolean value that indicates whether the state of the activity needs to be updated.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var needsSave: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the delegate for this user activity receives a [`userActivityWillSave(_:)`](../nsuseractivitydelegate/useractivitywillsave(__)~547de4.md) callback before the activity is sent for continuation on another device.

## See Also

### Registering and invalidating activities

- [`becomeCurrent()`](becomecurrent().md) — Marks the activity as currently in use by the user.
- [`resignCurrent()`](resigncurrent().md) — Marks this activity object as inactive without invalidating it.
- [`invalidate()`](invalidate().md) — Invalidates an activity and marks it as no longer eligible for continuation.
- [`deleteAllSavedUserActivities(completionHandler:)`](deleteallsaveduseractivities(completionhandler_)~4cbfe2.md) — Deletes all user activities created by your app.
- [`deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)`](deletesaveduseractivities(withpersistentidentifiers_completionhandler_)~bd48c1.md) — Deletes user activities created by your app that have the specified persistent identifiers.
