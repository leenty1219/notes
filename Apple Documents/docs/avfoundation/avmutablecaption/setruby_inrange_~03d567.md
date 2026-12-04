---
title: "setRuby:inRange:"
path: /documentation/avfoundation/avmutablecaption/setruby:inrange:
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/setruby:inrange:
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# setRuby:inRange:

*Instance Method*

Sets ruby text for a range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```occ
- (void) setRuby:(AVCaptionRuby *) ruby inRange:(NSRange) range;
```

## Parameters

- `ruby`: The ruby text.
- `range`: The range to which the ruby text applies.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`removeRubyInRange:`](removerubyinrange_~0f94d0.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`setTextCombine:inRange:`](settextcombine_inrange_~b49a93.md) — Sets text combine for a range.
- [`removeTextCombineInRange:`](removetextcombineinrange_~72ca6d.md) — Removes text combine from a range of text.
