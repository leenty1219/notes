---
title: "resignCurrent()"
path: /documentation/foundation/nsuseractivity/resigncurrent()
url: https://developer.apple.com/documentation/foundation/nsuseractivity/resigncurrent()
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# resignCurrent()

*Instance Method*

Marks this activity object as inactive without invalidating it.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func resignCurrent()
```

## Mentioned in

- [Supporting the creation of Quick Notes](../supporting-the-creation-of-quick-notes.md)

## Discussion

Calling this method marks the user activity as no longer current, but doesn’t invalidate it entirely. You can call this method when you want to stop advertising the activity for continuation and search indexing only temporarily. You may call [`becomeCurrent()`](becomecurrent().md) later to restore this object as the current activity.

## See Also

### Registering and invalidating activities

- [`becomeCurrent()`](becomecurrent().md) — Marks the activity as currently in use by the user.
- [`invalidate()`](invalidate().md) — Invalidates an activity and marks it as no longer eligible for continuation.
- [`needsSave`](needssave.md) — A Boolean value that indicates whether the state of the activity needs to be updated.
- [`deleteAllSavedUserActivities(completionHandler:)`](deleteallsaveduseractivities(completionhandler_)~4cbfe2.md) — Deletes all user activities created by your app.
- [`deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)`](deletesaveduseractivities(withpersistentidentifiers_completionhandler_)~bd48c1.md) — Deletes user activities created by your app that have the specified persistent identifiers.
