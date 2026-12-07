---
title: "result(value:)"
path: /documentation/appintents/intentresult/result(value:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(value:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Value>(value: Value) -> Self where Self == IntentResultContainer<Value, Never, Never, Never>, Value : _IntentValue
```

## Parameters

- `value`: The value produced by the `AppIntent`
