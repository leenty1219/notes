---
title: "isEligibleForHandoff"
path: /documentation/foundation/nsuseractivity/iseligibleforhandoff
url: https://developer.apple.com/documentation/foundation/nsuseractivity/iseligibleforhandoff
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# isEligibleForHandoff

*Instance Property*

A Boolean value that indicates whether the activity can continue on another device using Handoff.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var isEligibleForHandoff: Bool { get set }
```

## Mentioned in

- [Creating a user activity object](../creating-a-user-activity-object.md)

## Discussion

Set the value of this property to `true` for activities you can continue on a person’s other devices; otherwise, set it to `false`. The default value of this property is `true`.

For information about how to support Handoff in your app, see [Implementing Handoff in Your App](../implementing-handoff-in-your-app.md).

## See Also

### Enabling system behaviors

- [`isEligibleForSearch`](iseligibleforsearch.md) — A Boolean value that indicates whether to add the activity to the on-device index.
- [`isEligibleForPublicIndexing`](iseligibleforpublicindexing.md) — A Boolean value that indicates whether the activity is publicly accessible by all iOS users.
- [`isEligibleForPrediction`](iseligibleforprediction.md) — A Boolean value that determines whether Siri can suggest the activity as a shortcut.
- [`expirationDate`](expirationdate.md) — The date after which the activity is no longer eligible for Handoff or indexing.
