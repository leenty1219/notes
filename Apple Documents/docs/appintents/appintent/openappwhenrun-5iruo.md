---
title: "openAppWhenRun"
path: /documentation/appintents/appintent/openappwhenrun-5iruo
url: https://developer.apple.com/documentation/appintents/appintent/openappwhenrun-5iruo
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# openAppWhenRun

*Type Property*

A Boolean value that defines the presentation style for the intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var openAppWhenRun: Bool { get }
```

## Discussion

By default, the start workout intents set their `openAppWhenRun` property to `true`. To ensure these intents run as expected, don’t change the property’s value.
