---
title: "compare(_:)"
path: /documentation/corespotlight/cssuggestion/compare(_:)
url: https://developer.apple.com/documentation/corespotlight/cssuggestion/compare(_:)
kind: method
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# compare(_:)

*Instance Method*

Compares the suggestion with a second specified suggestion.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func compare(_ other: CSSuggestion) -> ComparisonResult
```

## Parameters

- `other`: The suggestion to compare to this suggestion.

## Return Value

Returns an `NSComparisonResult`.

## See Also

### Comparing suggestions

- [`compare(byRank:)`](compare(byrank_)~144f29.md)
