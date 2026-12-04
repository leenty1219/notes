---
title: "init(currentSuggestion:)"
path: /documentation/corespotlight/csuserquerycontext/init(currentsuggestion:)
url: https://developer.apple.com/documentation/corespotlight/csuserquerycontext/init(currentsuggestion:)
kind: init
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# init(currentSuggestion:)

*Initializer*

Creates a new query context object with an optional suggested search string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
init(currentSuggestion: CSSuggestion?)
```

## Parameters

- `currentSuggestion`: The suggested text completion that the person selected in your interface. Specify `nil` if the person hasn’t chosen a suggestion.

## Return Value

An initialized user query context object. Configure the properties of the returned object and use it to construct a [`CSUserQuery`](../csuserquery.md) object.
