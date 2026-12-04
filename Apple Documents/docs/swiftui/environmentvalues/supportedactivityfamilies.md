---
title: "supportedActivityFamilies"
path: /documentation/swiftui/environmentvalues/supportedactivityfamilies
url: https://developer.apple.com/documentation/swiftui/environmentvalues/supportedactivityfamilies
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+"
---

# supportedActivityFamilies

*Instance Property*

An environment value that that indicates potential rendered family for a Live Activity.

**Availability:** iOS 18.0+, iPadOS 18.0+

```swift
var supportedActivityFamilies: Set<ActivityFamily> { get set }
```

## Discussion

To detect the currently rendered activity family size, use the [`activityFamily`](activityfamily.md) environment variable. The `supportedActivityFamilies` environment value might only be useful if your make you make your Live Activity views available in a Swift package.
