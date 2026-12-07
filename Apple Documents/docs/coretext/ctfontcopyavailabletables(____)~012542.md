---
title: "CTFontCopyAvailableTables(_:_:)"
path: /documentation/coretext/ctfontcopyavailabletables(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcopyavailabletables(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCopyAvailableTables(_:_:)

*Function*

Returns an array of font table tags.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCopyAvailableTables(_ font: CTFont, _ options: CTFontTableOptions) -> CFArray?
```

## Parameters

- `font`: The font reference.
- `options`: The font table options.

## Return Value

An array of [`CTFontTableTag`](ctfonttabletag.md) values for the given font and the supplied options.

## Discussion

The returned set will contain unboxed values, which can be extracted like so:

```objc
CTFontTableTag tag = (CTFontTableTag)(uintptr_t)CFArrayGetValueAtIndex(tags, index);
```

## See Also

### Getting Font Table Data

- [`CTFontCopyTable(_:_:_:)`](ctfontcopytable(______)~71bfcc.md) — Returns a reference to the font table data.
