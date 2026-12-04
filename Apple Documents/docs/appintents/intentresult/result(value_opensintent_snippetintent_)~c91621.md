---
title: "result(value:opensIntent:snippetIntent:)"
path: /documentation/appintents/intentresult/result(value:opensintent:snippetintent:)
url: https://developer.apple.com/documentation/appintents/intentresult/result(value:opensintent:snippetintent:)
kind: method
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# result(value:opensIntent:snippetIntent:)

*Type Method*

Indicates that a completed app intent displays an interactive snippet and returns a value and another intent to open the originating app.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func result<Value>(value: Value, opensIntent: some AppIntent, snippetIntent: some SnippetIntent = EmptySnippetIntent()) -> Self where Self == IntentResultContainer<Value, Never, _SnippetIntentContainer, Never>, Value : _IntentValue
```

## Parameters

- `value`: The value that the app intent returns after completion.
- `opensIntent`: An app intent to open the originating app and show the intent’s result. additional functionality.
- `snippetIntent`: An app intent that displays an interactive snippet.
