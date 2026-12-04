---
title: "result(value:dialog:content:)"
path: /documentation/appintents/intentresult/result(value:dialog:content:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:dialog:content:)
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(value:dialog:content:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Value, Content>(value: Value, dialog: IntentDialog, @ViewBuilder content: () -> Content) -> Self where Self == IntentResultContainer<Value, Never, _SnippetViewContainer, IntentDialog>, Value : _IntentValue, Content : View
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `dialog`: A custom success dialog
- `content`: A custom View to display the result
