---
title: "result(opensIntent:)"
path: /documentation/appintents/intentresult/result(opensintent:)-8t8q8
url: https://developer.apple.com/documentation/appintents/intentresult/result(opensintent:)-8t8q8
kind: method
module: App Intents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# result(opensIntent:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
static func result(opensIntent: some AppIntent) -> Self where Self == IntentResultContainer<Never, Never, Never, Never>
```

## Parameters

- `opensIntent`: An `AppIntent` to shows the result of current intent
