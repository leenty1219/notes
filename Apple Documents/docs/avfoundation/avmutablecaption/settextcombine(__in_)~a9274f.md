---
title: "setTextCombine(_:in:)"
path: /documentation/avfoundation/avmutablecaption/settextcombine(_:in:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/settextcombine(_:in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# setTextCombine(_:in:)

*Instance Method*

Sets text combine for a range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func setTextCombine(_ textCombine: AVCaption.TextCombine, in range: NSRange)
```

## Parameters

- `textCombine`: The text combine.
- `range`: The range to which the text combine applies.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`setRuby(_:in:)`](setruby(__in_)~2ec2e8.md) — Sets ruby text for a range.
- [`removeRuby(in:)`](removeruby(in_)~20b35c.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`removeTextCombine(in:)`](removetextcombine(in_)~83d978.md) — Removes text combine from a range.
