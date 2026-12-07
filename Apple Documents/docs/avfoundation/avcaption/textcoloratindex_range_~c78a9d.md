---
title: "textColorAtIndex:range:"
path: /documentation/avfoundation/avcaption/textcoloratindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/textcoloratindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# textColorAtIndex:range:

*Instance Method*

Returns the text color at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (CGColorRef) textColorAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer that stores the range to which the returned text color applies.

## Return Value

The text color.

## See Also

### Accessing colors

- [`backgroundColorAtIndex:range:`](backgroundcoloratindex_range_~95b994.md) — Returns the background color at the index position.
