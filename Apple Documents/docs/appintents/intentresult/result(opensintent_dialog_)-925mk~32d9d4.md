---
title: "result(opensIntent:dialog:)"
path: /documentation/appintents/intentresult/result(opensintent:dialog:)-925mk
url: https://developer.apple.com/documentation/appintents/intentresult/result(opensintent:dialog:)-925mk
kind: method
module: App Intents
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS, watchOS 9.4+"
---

# result(opensIntent:dialog:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS, watchOS 9.4+

```swift
static func result<OpensAppIntent>(opensIntent: OpensAppIntent, dialog: IntentDialog) -> Self where Self == IntentResultContainer<Never, OpensAppIntent, Never, IntentDialog>, OpensAppIntent : AppIntent
```

## Parameters

- `opensIntent`: An `AppIntent` to shows the result of current intent
- `dialog`: A custom success dialog
