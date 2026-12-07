---
title: "invalidate()"
path: /documentation/foundation/nsuseractivity/invalidate()
url: https://developer.apple.com/documentation/foundation/nsuseractivity/invalidate()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidate()

*Instance Method*

Invalidates an activity and marks it as no longer eligible for continuation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func invalidate()
```

## Discussion

Call this method when the user stops engaging in the associated activity and that activity is no longer available. For example, you might call this method when the user closes the window associated with the activity. After calling this method on a user activity object, calling the [`becomeCurrent()`](becomecurrent().md) method on that object has no effect.

## See Also

### Registering and invalidating activities

- [`becomeCurrent()`](becomecurrent().md) — Marks the activity as currently in use by the user.
- [`resignCurrent()`](resigncurrent().md) — Marks this activity object as inactive without invalidating it.
- [`needsSave`](needssave.md) — A Boolean value that indicates whether the state of the activity needs to be updated.
- [`deleteAllSavedUserActivities(completionHandler:)`](deleteallsaveduseractivities(completionhandler_)~4cbfe2.md) — Deletes all user activities created by your app.
- [`deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)`](deletesaveduseractivities(withpersistentidentifiers_completionhandler_)~bd48c1.md) — Deletes user activities created by your app that have the specified persistent identifiers.
