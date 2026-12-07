---
title: "result(value:opensIntent:view:)"
path: /documentation/appintents/intentresult/result(value:opensintent:view:)-12wbo
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:opensintent:view:)-12wbo
kind: method
module: AppIntents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# result(value:opensIntent:view:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
static func result<Value, Content>(value: Value, opensIntent: some AppIntent, view: Content = EmptyView()) -> Self where Self == IntentResultContainer<Value, Never, _SnippetViewContainer, Never>, Value : _IntentValue, Content : View
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `opensIntent`: An `AppIntent` to shows the result of current intent
- `view`: A custom View to display the result
