---
title: "hasSchedule"
path: /documentation/healthkit/hkuserannotatedmedication/hasschedule
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedication/hasschedule
kind: property
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# hasSchedule

*Instance Property*

A Boolean value that indicates whether a medication has a schedule set up.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var hasSchedule: Bool { get }
```

## Discussion

The value is `true` for medications for which a person has set up reminders and `false` for medications that are only taken as needed.

> **Note**
>
> Scheduled medications can still be taken as needed.
