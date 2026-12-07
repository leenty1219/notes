---
title: "result(view:)"
path: /documentation/appintents/intentresult/result(view:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(view:)
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# result(view:)

*Type Method*

Indicates the `AppIntent` finished performing

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func result<Content>(view: Content = EmptyView()) -> Self where Self == IntentResultContainer<Never, Never, _SnippetViewContainer, Never>, Content : View
```

## Parameters

- `view`: A custom View to display the result
