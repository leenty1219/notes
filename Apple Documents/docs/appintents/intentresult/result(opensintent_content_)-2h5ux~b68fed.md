---
title: "result(opensIntent:content:)"
path: /documentation/appintents/intentresult/result(opensintent:content:)-2h5ux
url: https://developer.apple.com/documentation/appintents/intentresult/result(opensintent:content:)-2h5ux
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(opensIntent:content:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<OpensAppIntent, Content>(opensIntent: OpensAppIntent, @ViewBuilder content: () -> Content) -> Self where Self == IntentResultContainer<Never, OpensAppIntent, _SnippetViewContainer, Never>, OpensAppIntent : AppIntent, Content : View
```
