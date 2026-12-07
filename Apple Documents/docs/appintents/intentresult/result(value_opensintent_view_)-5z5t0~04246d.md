---
title: "result(value:opensIntent:view:)"
path: /documentation/appintents/intentresult/result(value:opensintent:view:)-5z5t0
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:opensintent:view:)-5z5t0
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(value:opensIntent:view:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Value, OpensAppIntent, Content>(value: Value, opensIntent: OpensAppIntent, view: Content = EmptyView()) -> Self where Self == IntentResultContainer<Value, OpensAppIntent, _SnippetViewContainer, Never>, Value : _IntentValue, OpensAppIntent : AppIntent, Content : View
```
