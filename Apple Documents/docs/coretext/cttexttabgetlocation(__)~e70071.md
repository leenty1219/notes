---
title: "CTTextTabGetLocation(_:)"
path: /documentation/coretext/cttexttabgetlocation(_:)
url: https://developer.apple.com/documentation/coretext/cttexttabgetlocation(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTextTabGetLocation(_:)

*Function*

Returns the tab’s ruler location.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTextTabGetLocation(_ tab: CTTextTab) -> Double
```

## Parameters

- `tab`: The tab whose location is obtained.

## Return Value

The tab’s ruler location relative to the back margin.

## See Also

### Getting Text Tab Data

- [`CTTextTabGetAlignment(_:)`](cttexttabgetalignment(__)~da2f78.md) — Returns the text alignment of the tab.
- [`CTTextTabGetOptions(_:)`](cttexttabgetoptions(__)~6e3b4b.md) — Returns the dictionary of attributes associated with the tab.
