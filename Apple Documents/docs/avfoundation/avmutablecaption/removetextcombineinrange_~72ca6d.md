---
title: "removeTextCombineInRange:"
path: /documentation/avfoundation/avmutablecaption/removetextcombineinrange:
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/removetextcombineinrange:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# removeTextCombineInRange:

*Instance Method*

Removes text combine from a range of text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (void) removeTextCombineInRange:(NSRange) range;
```

## Parameters

- `range`: The range from which the system removes text combine.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`setRuby:inRange:`](setruby_inrange_~03d567.md) — Sets ruby text for a range.
- [`removeRubyInRange:`](removerubyinrange_~0f94d0.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`setTextCombine:inRange:`](settextcombine_inrange_~b49a93.md) — Sets text combine for a range.
