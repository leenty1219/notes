---
title: "deleteAllSavedUserActivities(completionHandler:)"
path: /documentation/foundation/nsuseractivity/deleteallsaveduseractivities(completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuseractivity/deleteallsaveduseractivities(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 5.0+"
---

# deleteAllSavedUserActivities(completionHandler:)

*Type Method*

Deletes all user activities created by your app.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 5.0+

```swift
class func deleteAllSavedUserActivities(completionHandler handler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
class func deleteAllSavedUserActivities() async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `handler`: The block that the system invokes after deleting the user activities. Wait for the system to call this block to ensure that the system deletes the activities (or marks them for deletion).

## Discussion

Deletes all user activities stored by Core Spotlight or donated as Siri shortcuts.

## See Also

### Registering and invalidating activities

- [`becomeCurrent()`](becomecurrent().md) — Marks the activity as currently in use by the user.
- [`resignCurrent()`](resigncurrent().md) — Marks this activity object as inactive without invalidating it.
- [`invalidate()`](invalidate().md) — Invalidates an activity and marks it as no longer eligible for continuation.
- [`needsSave`](needssave.md) — A Boolean value that indicates whether the state of the activity needs to be updated.
- [`deleteSavedUserActivities(withPersistentIdentifiers:completionHandler:)`](deletesaveduseractivities(withpersistentidentifiers_completionhandler_)~bd48c1.md) — Deletes user activities created by your app that have the specified persistent identifiers.
