---
title: "result(value:actionButtonIntent:activityIdentifier:)"
path: /documentation/appintents/intentresult/result(value:actionbuttonintent:activityidentifier:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:actionbuttonintent:activityidentifier:)
kind: method
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# result(value:actionButtonIntent:activityIdentifier:)

*Type Method*

Creates a result container with a value, a follow-on intent, and an identifier.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
static func result<Value, Intent>(value: Value, actionButtonIntent: Intent, activityIdentifier: String) -> Self where Self == IntentResultContainer<Value, Never, Never, Never>, Value : _IntentValue, Intent : AppIntent
```

## Parameters

- `value`: The value produced by the `AppIntent`
- `actionButtonIntent`: A follow-on intent that can run next.
- `activityIdentifier`: An identifier for the follow-on intent.
