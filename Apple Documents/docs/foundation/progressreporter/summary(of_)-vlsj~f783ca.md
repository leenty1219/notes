---
title: "summary(of:)"
path: /documentation/foundation/progressreporter/summary(of:)-vlsj
url: https://developer.apple.com/documentation/foundation/progressreporter/summary(of:)-vlsj
kind: method
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# summary(of:)

*Instance Method*

Returns a summary for the specified duration property across the progress subtree.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final func summary<P>(of property: KeyPath<ProgressManager.Properties, P.Type>) -> Duration where P : ProgressManager.Property, P.Summary == Duration, P.Value == Duration
```

## Parameters

- `property`: The type of the duration property to summarize. Must be a property where both the value and summary types are `Duration`.

## Return Value

The aggregated summary value for the specified property across the entire subtree.

## Discussion

This method aggregates the values of a custom duration property from the underlying progress manager and all its children, returning a consolidated summary value.
