---
title: "frequentPushesEnabled"
path: /documentation/activitykit/activityauthorizationinfo/frequentpushesenabled
url: https://developer.apple.com/documentation/activitykit/activityauthorizationinfo/frequentpushesenabled
kind: property
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# frequentPushesEnabled

*Instance Property*

A Boolean value that indicates whether a person permitted you to update Live Activities with frequent ActivityKit push notifications.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
final var frequentPushesEnabled: Bool { get }
```

## Mentioned in

- [Starting and updating Live Activities with ActivityKit push notifications](../starting-and-updating-live-activities-with-activitykit-push-notifications.md)

## See Also

### Observing availability of frequent ActivityKit push notifications

- [`frequentPushEnablementUpdates`](frequentpushenablementupdates-swift.property.md) — An asynchronous sequence you use to observe whether a person permitted you to update Live Activities with frequent ActivityKit push notifications.
- [`ActivityAuthorizationInfo.FrequentPushEnablementUpdates`](frequentpushenablementupdates-swift.struct.md) — A structure that can observe whether you can update Live Activities with frequent ActivityKit push notifications.
