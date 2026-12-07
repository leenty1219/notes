---
title: "result(opensIntent:snippetIntent:)"
path: /documentation/appintents/intentresult/result(opensintent:snippetintent:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(opensintent:snippetintent:)
kind: method
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# result(opensIntent:snippetIntent:)

*Type Method*

Indicates that a completed app intent displays an interactive snippet and returns another intent to open the originating app.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func result(opensIntent: some AppIntent, snippetIntent: some SnippetIntent = EmptySnippetIntent()) -> Self where Self == IntentResultContainer<Never, Never, _SnippetIntentContainer, Never>
```

## Parameters

- `opensIntent`: An app intent to open the originating app and show the intent’s result.
- `snippetIntent`: The intent responsible for presenting a snippet for this result
