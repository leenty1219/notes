---
title: "result(value:dialog:view:)"
path: /documentation/appintents/intentresult/result(value:dialog:view:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:dialog:view:)
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(value:dialog:view:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Value, Content>(value: Value, dialog: IntentDialog, view: Content = EmptyView()) -> Self where Self == IntentResultContainer<Value, Never, _SnippetViewContainer, IntentDialog>, Value : _IntentValue, Content : View
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `dialog`: A custom success dialog
- `view`: A custom View to display the result
