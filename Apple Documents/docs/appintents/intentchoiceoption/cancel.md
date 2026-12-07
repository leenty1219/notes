---
title: "cancel"
path: /documentation/appintents/intentchoiceoption/cancel
url: https://developer.apple.com/documentation/appintents/intentchoiceoption/cancel
kind: property
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# cancel

*Type Property*

A system-provided option that cancel the app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var cancel: IntentChoiceOption { get }
```

## Discussion

Selecting this option causes the [`requestChoice(between:dialog:)`](../appintent/requestchoice(between_dialog_)~7d69dc.md) method to throw a cancellation error.
