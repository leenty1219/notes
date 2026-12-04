---
title: "CTFontCopyTable(_:_:_:)"
path: /documentation/coretext/ctfontcopytable(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopytable(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyTable(_:_:_:)

*Function*

Returns a reference to the font table data.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyTable(_ font: CTFont, _ table: CTFontTableTag, _ options: CTFontTableOptions) -> CFData?
```

## Parameters

- `font`: The font reference.
- `table`: The font table identifier as a [`CTFontTableTag`](ctfonttabletag.md) constant. See [`CTFontTableTag`](ctfonttabletag.md) for possible values.
- `options`: The font table options.

## Return Value

A retained reference to the font table data as a [`CFData`](../corefoundation/cfdata.md) object. The table data is not actually copied; however, the data reference must be released.

## See Also

### Getting Font Table Data

- [`CTFontCopyAvailableTables(_:_:)`](ctfontcopyavailabletables(____)~012542.md) — Returns an array of font table tags.
