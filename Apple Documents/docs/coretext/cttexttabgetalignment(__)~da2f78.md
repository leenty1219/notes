---
title: "CTTextTabGetAlignment(_:)"
path: /documentation/coretext/cttexttabgetalignment(_:)
url: https://developer.apple.com/documentation/coretext/cttexttabgetalignment(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTextTabGetAlignment(_:)

*Function*

Returns the text alignment of the tab.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTextTabGetAlignment(_ tab: CTTextTab) -> CTTextAlignment
```

## Parameters

- `tab`: The tab whose text alignment is obtained.

## Return Value

The tab’s text alignment value.

## See Also

### Getting Text Tab Data

- [`CTTextTabGetLocation(_:)`](cttexttabgetlocation(__)~e70071.md) — Returns the tab’s ruler location.
- [`CTTextTabGetOptions(_:)`](cttexttabgetoptions(__)~6e3b4b.md) — Returns the dictionary of attributes associated with the tab.
