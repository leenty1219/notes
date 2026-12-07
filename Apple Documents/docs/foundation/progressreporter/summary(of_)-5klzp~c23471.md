---
title: "summary(of:)"
path: /documentation/foundation/progressreporter/summary(of:)-5klzp
url: https://developer.apple.com/documentation/foundation/progressreporter/summary(of:)-5klzp
kind: method
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# summary(of:)

*Instance Method*

Returns a summary for the specified string property across the progress subtree.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final func summary<P>(of property: KeyPath<ProgressManager.Properties, P.Type>) -> [String?] where P : ProgressManager.Property, P.Summary == [String?], P.Value == String?
```

## Parameters

- `property`: The type of the string property to summarize. Must be a property where both the value and summary types are `String`.

## Return Value

The aggregated summary value for the specified property across the entire subtree.

## Discussion

This method aggregates the values of a custom string property from the underlying progress manager and all its children, returning a consolidated summary value.
