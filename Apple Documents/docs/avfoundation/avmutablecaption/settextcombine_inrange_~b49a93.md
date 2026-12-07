---
title: "setTextCombine:inRange:"
path: /documentation/avfoundation/avmutablecaption/settextcombine:inrange:
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/settextcombine:inrange:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# setTextCombine:inRange:

*Instance Method*

Sets text combine for a range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (void) setTextCombine:(AVCaptionTextCombine) textCombine inRange:(NSRange) range;
```

## Parameters

- `textCombine`: The text combine.
- `range`: The range to which the text combine applies.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`setRuby:inRange:`](setruby_inrange_~03d567.md) — Sets ruby text for a range.
- [`removeRubyInRange:`](removerubyinrange_~0f94d0.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`removeTextCombineInRange:`](removetextcombineinrange_~72ca6d.md) — Removes text combine from a range of text.
