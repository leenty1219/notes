---
title: "result(actionButtonIntent:dialog:)"
path: /documentation/appintents/intentresult/result(actionbuttonintent:dialog:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(actionbuttonintent:dialog:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(actionButtonIntent:dialog:)

*Type Method*

Indicates the Intent finished performing with an `AppIntent` to continue with

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Intent>(actionButtonIntent: Intent, dialog: IntentDialog) -> Self where Self == IntentResultContainer<Never, Never, Never, IntentDialog>, Intent : AppIntent
```

## Parameters

- `actionButtonIntent`: The `AppIntent` used perform next
- `dialog`: A custom success dialog
