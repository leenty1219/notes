---
title: "result(value:opensIntent:dialog:view:)"
path: /documentation/appintents/intentresult/result(value:opensintent:dialog:view:)-88j6a
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:opensintent:dialog:view:)-88j6a
kind: method
module: AppIntents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# result(value:opensIntent:dialog:view:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
static func result<Value, Content>(value: Value, opensIntent: some AppIntent, dialog: IntentDialog, view: Content = EmptyView()) -> Self where Self == IntentResultContainer<Value, Never, _SnippetViewContainer, IntentDialog>, Value : _IntentValue, Content : View
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `opensIntent`: An `AppIntent` to shows the result of current intent
- `dialog`: A custom success dialog
- `view`: A custom View to display the result
