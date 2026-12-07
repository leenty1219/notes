---
title: "startDate"
path: /documentation/healthkit/hkworkoutbuilder/startdate
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/startdate
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# startDate

*Instance Property*

The workout’s start date and time.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
var startDate: Date? { get }
```

## See Also

### Starting the workout

- [`beginCollection(withStart:completion:)`](begincollection(withstart_completion_)~20cc9c.md) — Sets the workout’s start date and begins building the workout.
- [`elapsedTime(at:)`](elapsedtime(at_)~8e387c.md) — Calculates the duration of the workout at the specified time.
