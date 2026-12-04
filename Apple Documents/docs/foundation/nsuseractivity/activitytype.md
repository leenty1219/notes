---
title: "activityType"
path: /documentation/foundation/nsuseractivity/activitytype
url: https://developer.apple.com/documentation/foundation/nsuseractivity/activitytype
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# activityType

*Instance Property*

The user activity object’s activity type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var activityType: String { get }
```

## Mentioned in

- [Implementing Handoff in Your App](../implementing-handoff-in-your-app.md)

## Discussion

This property is set at initialization time and can’t be changed later. Typically, you specify activity type strings using a reverse-DNS format that uniquely identifies the activity.

## See Also

### Describing the activity

- [`title`](title.md) — An optional, user-visible title for this activity, such as a document name or web page title.
- [`keywords`](keywords.md) — A set of localized keywords that can help users find the activity in search results.
- [`persistentIdentifier`](persistentidentifier.md) — A unique and persistent value you use to identify the activity.
- [`NSUserActivityPersistentIdentifier`](../nsuseractivitypersistentidentifier.md) — The type that defines a persistent identifier value for an activity.
- [`contentAttributeSet`](contentattributeset.md) — A set of properties that describe the activity.
