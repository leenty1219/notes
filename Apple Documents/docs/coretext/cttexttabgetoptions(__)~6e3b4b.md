---
title: "CTTextTabGetOptions(_:)"
path: /documentation/coretext/cttexttabgetoptions(_:)
url: https://developer.apple.com/documentation/coretext/cttexttabgetoptions(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTextTabGetOptions(_:)

*Function*

Returns the dictionary of attributes associated with the tab.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTextTabGetOptions(_ tab: CTTextTab) -> CFDictionary?
```

## Parameters

- `tab`: The tab whose attributes are obtained.

## Return Value

The dictionary of attributes associated with the tab, or if no dictionary is present, `NULL`.

## See Also

### Getting Text Tab Data

- [`CTTextTabGetAlignment(_:)`](cttexttabgetalignment(__)~da2f78.md) — Returns the text alignment of the tab.
- [`CTTextTabGetLocation(_:)`](cttexttabgetlocation(__)~e70071.md) — Returns the tab’s ruler location.
