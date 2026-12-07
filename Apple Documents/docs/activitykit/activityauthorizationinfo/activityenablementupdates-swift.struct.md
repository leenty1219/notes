---
title: "ActivityAuthorizationInfo.ActivityEnablementUpdates"
path: /documentation/activitykit/activityauthorizationinfo/activityenablementupdates-swift.struct
url: https://developer.apple.com/documentation/activitykit/activityauthorizationinfo/activityenablementupdates-swift.struct
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# ActivityAuthorizationInfo.ActivityEnablementUpdates

*Structure*

A structure that offers functionality to observe whether your app can start a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct ActivityEnablementUpdates
```

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](activityenablementupdates-swift.struct/makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.
- [`ActivityAuthorizationInfo.ActivityEnablementUpdates.Iterator`](activityenablementupdates-swift.struct/iterator.md) — An iterator for accessing individual data entries from the series.
- [`ActivityAuthorizationInfo.ActivityEnablementUpdates.Element`](activityenablementupdates-swift.struct/element.md) — The type of element this asynchronous sequence produces.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Observing Live Activity permission changes

- [`areActivitiesEnabled`](areactivitiesenabled.md) — A Boolean value that indicates whether your app can start a Live Activity.
- [`activityEnablementUpdates`](activityenablementupdates-swift.property.md) — An asynchronous sequence you use to observe whether your app can start a Live Activity.
- [`init()`](init().md) — Creates an object you use to observe user authorizations for starting Live Activities and updating them with ActivityKit push notifications.
