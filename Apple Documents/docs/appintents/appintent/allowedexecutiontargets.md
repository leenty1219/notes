---
title: "allowedExecutionTargets"
path: /documentation/appintents/appintent/allowedexecutiontargets
url: https://developer.apple.com/documentation/appintents/appintent/allowedexecutiontargets
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# allowedExecutionTargets

*Type Property*

The list of targets this intent can be executed against.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static var allowedExecutionTargets: IntentExecutionTargets { get }
```

## Mentioned in

- [Configuring the runtime behavior of your app intents](../configuring-the-runtime-behavior-of-your-app-intents.md)

## Discussion

By default, an intent can be executed against any target. Use this property to restrict execution to specific targets such as the main app, an App Intents extension, or a WidgetKit extension.

## Default Implementations

### AppIntent Implementations

- [`allowedExecutionTargets`](allowedexecutiontargets-91kol.md) — The list of targets this intent can be executed against.

## See Also

### Specifying the intent’s allowed target

- [`IntentExecutionTargets`](../intentexecutiontargets.md) — A set of options that describes which process performs an intent or entity query.
- [`AppIntent.ExecutionTargets`](executiontargets.md)
