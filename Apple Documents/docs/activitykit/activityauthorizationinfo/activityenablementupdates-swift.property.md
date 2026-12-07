---
title: "activityEnablementUpdates"
path: /documentation/activitykit/activityauthorizationinfo/activityenablementupdates-swift.property
url: https://developer.apple.com/documentation/activitykit/activityauthorizationinfo/activityenablementupdates-swift.property
kind: property
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# activityEnablementUpdates

*Instance Property*

An asynchronous sequence you use to observe whether your app can start a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
final let activityEnablementUpdates: ActivityAuthorizationInfo.ActivityEnablementUpdates
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## See Also

### Observing Live Activity permission changes

- [`areActivitiesEnabled`](areactivitiesenabled.md) — A Boolean value that indicates whether your app can start a Live Activity.
- [`ActivityAuthorizationInfo.ActivityEnablementUpdates`](activityenablementupdates-swift.struct.md) — A structure that offers functionality to observe whether your app can start a Live Activity.
- [`init()`](init().md) — Creates an object you use to observe user authorizations for starting Live Activities and updating them with ActivityKit push notifications.
