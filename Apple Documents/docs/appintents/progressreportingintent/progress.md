---
title: "progress"
path: /documentation/appintents/progressreportingintent/progress
url: https://developer.apple.com/documentation/appintents/progressreportingintent/progress
kind: property
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# progress

*Instance Property*

An object representing the progress of the intent’s action.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
var progress: Progress { get }
```

## Discussion

You can update  the progress as your action moves forward. Note that the system receives an update of the progress.

> **Warning**
>
> This progress is available only in the app intent’s [`perform()`](../appintent/perform().md) method. Trying to access the progress object outside of the `perform()` method results in a crash.
