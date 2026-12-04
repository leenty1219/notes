---
title: "delegate"
path: /documentation/foundation/nsuseractivity/delegate
url: https://developer.apple.com/documentation/foundation/nsuseractivity/delegate
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

The user activity object’s delegate.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
weak var delegate: (any NSUserActivityDelegate)? { get set }
```

## Discussion

The user activity delegate is informed when the activity is being saved or continued. For more information on how to implement the delegate, see [`NSUserActivityDelegate`](../nsuseractivitydelegate.md).

## See Also

### Monitoring activity-related behaviors

- [`NSUserActivityDelegate`](../nsuseractivitydelegate.md) — The interface through which a user activity instance notifies its delegate of updates.
