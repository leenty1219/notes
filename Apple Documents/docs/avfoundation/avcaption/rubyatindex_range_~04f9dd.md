---
title: "rubyAtIndex:range:"
path: /documentation/avfoundation/avcaption/rubyatindex:range:
url: https://developer.apple.com/documentation/avfoundation/avcaption/rubyatindex:range:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# rubyAtIndex:range:

*Instance Method*

Returns the ruby text at the index position.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (AVCaptionRuby *) rubyAtIndex:(NSInteger) index range:(NSRange *) outRange;
```

## Parameters

- `index`: A character position in the caption text.
- `outRange`: A pointer that stores the range to which the returned ruby text applies.

## Return Value

The ruby text.

## See Also

### Accessing advanced typography

- [`AVCaption.Ruby`](ruby.md) — An object that presents ruby characters.
- [`textCombineAtIndex:range:`](textcombineatindex_range_~491165.md) — Returns the text combine at the index position.
- [`AVCaption.TextCombine`](textcombine.md) — The caption’s supported rendering policy options.
