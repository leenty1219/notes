---
title: "activitySummary"
path: /documentation/healthkitui/hkactivityringview/activitysummary
url: https://developer.apple.com/documentation/healthkitui/hkactivityringview/activitysummary
kind: property
module: HealthKitUI
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# activitySummary

*Instance Property*

The active summary displayed by the activity ring view.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
var activitySummary: HKActivitySummary? { get set }
```

## Discussion

Any changes made directly to this property are not animated. To animate changes, use # [`setActivitySummary(_:animated:)`](setactivitysummary(__animated_)~b76a1c.md) instead.

## See Also

### Setting the activity summary

- [`setActivitySummary(_:animated:)`](setactivitysummary(__animated_)~b76a1c.md) — Sets the activity summary displayed by the activity ring view.
