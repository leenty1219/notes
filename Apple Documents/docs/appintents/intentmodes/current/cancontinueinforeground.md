---
title: "canContinueInForeground"
path: /documentation/appintents/intentmodes/current/cancontinueinforeground
url: https://developer.apple.com/documentation/appintents/intentmodes/current/cancontinueinforeground
kind: property
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# canContinueInForeground

*Instance Property*

A Boolean value that indicates whether running the app intent in the foreground is possible.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var canContinueInForeground: Bool { get }
```

## Discussion

Check the value of this property to determine if running the app intent in the foreground is supported in the current context. Typically, you check this value if your app intent supports both foreground and background runtime modes, and need to switch from background to foreground.
