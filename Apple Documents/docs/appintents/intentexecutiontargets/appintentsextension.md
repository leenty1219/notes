---
title: "appIntentsExtension"
path: /documentation/appintents/intentexecutiontargets/appintentsextension
url: https://developer.apple.com/documentation/appintents/intentexecutiontargets/appintentsextension
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# appIntentsExtension

*Type Property*

The system performs the intent or query in your app intents extension.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static var appIntentsExtension: IntentExecutionTargets { get }
```

## See Also

### Specifying the target

- [`default`](default.md) — The system performs the intent or query in any available target.
- [`main`](main.md) — The system performs the intent or query in the main app process.
- [`widgetKitExtension`](widgetkitextension.md) — The system performs the intent or query in a widget extension.
