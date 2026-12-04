---
title: "completerDidUpdateResults(_:)"
path: /documentation/mapkit/mklocalsearchcompleterdelegate/completerdidupdateresults(_:)
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleterdelegate/completerdidupdateresults(_:)
kind: method
module: MapKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# completerDidUpdateResults(_:)

*Instance Method*

Tells the method when the specified search completer updates its array of search completions.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```swift
optional func completerDidUpdateResults(_ completer: MKLocalSearchCompleter)
```

## Parameters

- `completer`: The search completer object with updated results.

## Discussion

After receiving results from a query, the search completer updates its [`results`](../mklocalsearchcompleter/results.md) property with the new [`MKLocalSearchCompletion`](../mklocalsearchcompletion.md) objects and calls this method. Use this method to update your app’s interface based on the new search results. For example, you might update a table that you use to display search results to the user.

## See Also

### Getting the search results

- [`completer(_:didFailWithError:)`](completer(__didfailwitherror_)~6e7a63.md) — Tells the method when the specified search completer is unable to generate a list of search results.
