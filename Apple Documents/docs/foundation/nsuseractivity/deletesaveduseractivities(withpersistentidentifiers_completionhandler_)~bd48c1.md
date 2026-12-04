---
title: "deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)"
path: /documentation/foundation/nsuseractivity/deletesaveduseractivities(withpersistentidentifiers:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuseractivity/deletesaveduseractivities(withpersistentidentifiers:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 5.0+"
---

# deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)

*Type Method*

Deletes user activities created by your app that have the specified persistent identifiers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 5.0+

```swift
class func deleteSavedUserActivities(withPersistentIdentifiers persistentIdentifiers: [NSUserActivityPersistentIdentifier], completionHandler handler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
class func deleteSavedUserActivities(withPersistentIdentifiers persistentIdentifiers: [NSUserActivityPersistentIdentifier]) async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `persistentIdentifiers`: The list of persistent identifiers that the system uses to determine which user activities to delete.
- `handler`: The block that the system invokes after deleting the user activities. Wait for the system to call this block to ensure that the system deletes the activities (or marks them for deletion).

## Discussion

Deletes user activities with a persistent identifier matching any identifier in the `persistentIdentifiers` array.

## See Also

### Registering and invalidating activities

- [`becomeCurrent()`](becomecurrent().md) — Marks the activity as currently in use by the user.
- [`resignCurrent()`](resigncurrent().md) — Marks this activity object as inactive without invalidating it.
- [`invalidate()`](invalidate().md) — Invalidates an activity and marks it as no longer eligible for continuation.
- [`needsSave`](needssave.md) — A Boolean value that indicates whether the state of the activity needs to be updated.
- [`deleteAllSavedUserActivities(completionHandler:)`](deleteallsaveduseractivities(completionhandler_)~4cbfe2.md) — Deletes all user activities created by your app.
