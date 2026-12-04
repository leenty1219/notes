---
title: "deferred"
path: /documentation/appintents/intentmodes/foregroundmode/deferred
url: https://developer.apple.com/documentation/appintents/intentmodes/foregroundmode/deferred
kind: property
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# deferred

*Type Property*

An option to bring the app to the foreground while running the intent’s action or shortly before the action completes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var deferred: IntentModes.ForegroundMode { get }
```

## Discussion

This option ensures the transition of the app to the foreground. Call the [`continueInForeground(_:alwaysConfirm:)`](../../appintent/continueinforeground(__alwaysconfirm_)~3ba6eb.md) or [`needsToContinueInForegroundError(_:alwaysConfirm:)`](../../appintent/needstocontinueinforegrounderror(__alwaysconfirm_)~63a827.md) method from your intent’s [`perform()`](../../appintent/perform().md) method to transition to the foreground at the time you choose. If you don’t call one of these methods, the system transitions the app to the foreground at the end of your [`perform()`](../../appintent/perform().md) method.
