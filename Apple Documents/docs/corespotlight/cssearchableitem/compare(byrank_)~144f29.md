---
title: "compare(byRank:)"
path: /documentation/corespotlight/cssearchableitem/compare(byrank:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/compare(byrank:)
kind: method
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# compare(byRank:)

*Instance Method*

Compares two items by rank and returns the result.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func compare(byRank other: CSSearchableItem) -> ComparisonResult
```

## Parameters

- `other`: The other item to compare against the current one.

## Return Value

A comparison result that indicates the ranked order of the items.

## Discussion

Call this function when you want to compare the current item with the one you specify. The method compares the ranks of the items.
