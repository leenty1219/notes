---
title: "result(snippetIntent:)"
path: /documentation/appintents/intentresult/result(snippetintent:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(snippetintent:)
kind: method
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# result(snippetIntent:)

*Type Method*

Indicates that a completed app intent displays an interactive snippet.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func result(snippetIntent: some SnippetIntent = EmptySnippetIntent()) -> Self where Self == IntentResultContainer<Never, Never, _SnippetIntentContainer, Never>
```

## Parameters

- `snippetIntent`: An app intent that displays an interactive snippet.
