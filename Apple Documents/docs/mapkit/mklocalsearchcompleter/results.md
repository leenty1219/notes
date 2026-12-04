---
title: "results"
path: /documentation/mapkit/mklocalsearchcompleter/results
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/results
kind: property
module: MapKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# results

*Instance Property*

The most recently received search completions.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```swift
var results: [MKLocalSearchCompletion] { get }
```

## Discussion

This property is `nil` initially. After a successful query, the search completer sets this property to the array of [`MKLocalSearchCompletion`](../mklocalsearchcompletion.md) objects that the query returns. Each new successful query replaces the previous value of this property.
