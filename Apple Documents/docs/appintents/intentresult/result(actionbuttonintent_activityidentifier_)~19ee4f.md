---
title: "result(actionButtonIntent:activityIdentifier:)"
path: /documentation/appintents/intentresult/result(actionbuttonintent:activityidentifier:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(actionbuttonintent:activityidentifier:)
kind: method
module: App Intents
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+"
---

# result(actionButtonIntent:activityIdentifier:)

*Type Method*

Indicates the Intent finished performing with an `AppIntent` to continue with

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS, watchOS 10.2+

```swift
static func result<Intent>(actionButtonIntent: Intent, activityIdentifier: String) -> Self where Self == IntentResultContainer<Never, Never, Never, Never>, Intent : AppIntent
```

## Parameters

- `actionButtonIntent`: The `AppIntent` used perform next
- `activityIdentifier`: The identifier for the activity.
