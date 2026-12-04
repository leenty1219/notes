---
title: "rulerAttributes(in:)"
path: /documentation/foundation/nsattributedstring/rulerattributes(in:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/rulerattributes(in:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# rulerAttributes(in:)

*Instance Method*

Returns the ruler (paragraph) attributes in effect for the characters within the specified range.

**Availability:** macOS 10.0+

```swift
func rulerAttributes(in range: NSRange) -> [NSAttributedString.Key : Any]
```

## Parameters

- `range`: The range.

## Return Value

A dictionary containing the ruler attributes in the range.

## Discussion

The only ruler attribute currently defined is that named by [`paragraphStyle`](key/paragraphstyle.md). Use this method to obtain attributes that are to be copied or pasted with “copy ruler” operations.

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `aRange` lies beyond the end of the receiver’s characters.

## See Also

### Getting font attribute information

- [`fontAttributes(in:)`](fontattributes(in_)~cf8a90.md) — Returns the font attributes in effect for the character at the specified location.
