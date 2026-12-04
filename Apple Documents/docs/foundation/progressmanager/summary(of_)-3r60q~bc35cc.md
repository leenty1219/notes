---
title: "summary(of:)"
path: /documentation/foundation/progressmanager/summary(of:)-3r60q
url: https://developer.apple.com/documentation/foundation/progressmanager/summary(of:)-3r60q
kind: method
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# summary(of:)

*Instance Method*

Returns a summary for a custom integer property across the progress subtree.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final func summary<P>(of property: KeyPath<ProgressManager.Properties, P.Type>) -> P.Summary where P : ProgressManager.Property, P.Summary == Int, P.Value == Int
```

## Parameters

- `property`: The type of the integer property to summarize. Must be a property where both the value and summary types are `Int`.

## Return Value

An `Int` summary value for the specified property.

## Discussion

This method aggregates the values of a custom integer property from this progress manager and all its children, returning a consolidated summary value.
