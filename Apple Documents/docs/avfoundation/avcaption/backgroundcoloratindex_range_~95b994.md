---
title: "backgroundColorAtIndex:range:"
path: /documentation/avfoundation/avcaption/backgroundcoloratindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/backgroundcoloratindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# backgroundColorAtIndex:range:

*Instance Method*

Returns the background color at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (CGColorRef) backgroundColorAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer that stores the range to which the returned background color applies.

## Return Value

The background color.

## See Also

### Accessing colors

- [`textColorAtIndex:range:`](textcoloratindex_range_~c78a9d.md) — Returns the text color at the index position.
