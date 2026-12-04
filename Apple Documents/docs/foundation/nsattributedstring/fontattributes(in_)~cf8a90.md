---
title: "fontAttributes(in:)"
path: /documentation/foundation/nsattributedstring/fontattributes(in:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/fontattributes(in:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# fontAttributes(in:)

*Instance Method*

Returns the font attributes in effect for the character at the specified location.

**Availability:** macOS 10.0+

```swift
func fontAttributes(in range: NSRange) -> [NSAttributedString.Key : Any]
```

## Parameters

- `range`: The range.

## Return Value

A dictionary containing the font attributes for the range.

## Discussion

The dictionary attributes are all those listed in `Character Attributes`, except [`link`](key/link.md), [`paragraphStyle`](key/paragraphstyle.md), and [`attachment`](key/attachment.md).

Use this method to obtain font attributes that are to be copied or pasted with “copy font” operations.

Raises an `NSRangeException` if any part of `aRange` lies beyond the end of the receiver’s characters.

## See Also

### Getting font attribute information

- [`rulerAttributes(in:)`](rulerattributes(in_)~e6965f.md) — Returns the ruler (paragraph) attributes in effect for the characters within the specified range.
