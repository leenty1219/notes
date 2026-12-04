---
title: "result(opensIntent:content:)"
path: /documentation/appintents/intentresult/result(opensintent:content:)-965vk
url: https://developer.apple.com/documentation/appintents/intentresult/result(opensintent:content:)-965vk
kind: method
module: AppIntents
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# result(opensIntent:content:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
static func result<Content>(opensIntent: some AppIntent, @ViewBuilder content: () -> Content) -> Self where Self == IntentResultContainer<Never, Never, _SnippetViewContainer, Never>, Content : View
```

## Parameters

- `opensIntent`: An `AppIntent` to shows the result of current intent
- `content`: A custom View to display the result
