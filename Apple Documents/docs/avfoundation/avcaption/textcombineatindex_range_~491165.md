---
title: "textCombineAtIndex:range:"
path: /documentation/avfoundation/avcaption/textcombineatindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/textcombineatindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# textCombineAtIndex:range:

*Instance Method*

Returns the text combine at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (AVCaptionTextCombine) textCombineAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer that stores the range to which the returned text combine applies.

## Return Value

The text combine.

## See Also

### Accessing advanced typography

- [`rubyAtIndex:range:`](rubyatindex_range_~04f9dd.md) — Returns the ruby text at the index position.
- [`AVCaption.Ruby`](ruby.md) — An object that presents ruby characters.
- [`AVCaption.TextCombine`](textcombine.md) — The caption’s supported rendering policy options.
