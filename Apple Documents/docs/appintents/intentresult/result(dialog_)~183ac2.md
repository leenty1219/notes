---
title: "result(dialog:)"
path: /documentation/appintents/intentresult/result(dialog:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(dialog:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(dialog:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result(dialog: IntentDialog) -> Self where Self == IntentResultContainer<Never, Never, Never, IntentDialog>
```

## Parameters

- `dialog`: A custom success dialog
