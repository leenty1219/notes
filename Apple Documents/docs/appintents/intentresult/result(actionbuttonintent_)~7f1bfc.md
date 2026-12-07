---
title: "result(actionButtonIntent:)"
path: /documentation/appintents/intentresult/result(actionbuttonintent:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(actionbuttonintent:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(actionButtonIntent:)

*Type Method*

Indicates the Intent finished performing with an `AppIntent` to continue with

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Intent>(actionButtonIntent: Intent) -> Self where Self == IntentResultContainer<Never, Never, Never, Never>, Intent : AppIntent
```

## Parameters

- `actionButtonIntent`: The `AppIntent` used perform next

## Mentioned in

- [Responding to the Action button on Apple Watch Ultra](../actionbuttonarticle.md)
