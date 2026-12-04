---
title: "result(value:opensIntent:dialog:)"
path: /documentation/appintents/intentresult/result(value:opensintent:dialog:)-1eg3x
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:opensintent:dialog:)-1eg3x
kind: method
module: App Intents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# result(value:opensIntent:dialog:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
static func result<Value>(value: Value, opensIntent: some AppIntent, dialog: IntentDialog) -> Self where Self == IntentResultContainer<Value, Never, Never, IntentDialog>, Value : _IntentValue
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `opensIntent`: An `AppIntent` to shows the result of current intent
- `dialog`: A custom success dialog
