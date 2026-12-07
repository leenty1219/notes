---
title: "result(value:actionButtonIntent:dialog:)"
path: /documentation/appintents/intentresult/result(value:actionbuttonintent:dialog:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:actionbuttonintent:dialog:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(value:actionButtonIntent:dialog:)

*Type Method*

Indicates the Intent finished performing with an `AppIntent` to continue with

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Value, Intent>(value: Value, actionButtonIntent: Intent, dialog: IntentDialog) -> Self where Self == IntentResultContainer<Value, Never, Never, IntentDialog>, Value : _IntentValue, Intent : AppIntent
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `actionButtonIntent`: The `AppIntent` used perform next
- `dialog`: A custom success dialog
