---
title: "intersection(_:)"
path: /documentation/coremedia/cmtimerange/intersection(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimerange/intersection(_:)
kind: method
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# intersection(_:)

*Instance Method*

Returns a new time range with the time elements that are common to both this time range and the given time range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func intersection(_ otherRange: CMTimeRange) -> CMTimeRange
```

## Parameters

- `otherRange`: A time range to intersect.

## Return Value

A time range that represents the largest intersection of the input.

## See Also

### Combining Time Ranges

- [`union(_:)`](union(__)~601923.md) — Returns a new time range with the time elements of both this time range and the given time range.
