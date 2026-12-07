---
title: "setRuby(_:in:)"
path: /documentation/avfoundation/avmutablecaption/setruby(_:in:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/setruby(_:in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# setRuby(_:in:)

*Instance Method*

Sets ruby text for a range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func setRuby(_ rubyText: AVCaption.Ruby, in range: NSRange)
```

## Parameters

- `rubyText`: The ruby text.
- `range`: The range to which the ruby text applies.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`removeRuby(in:)`](removeruby(in_)~20b35c.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`setTextCombine(_:in:)`](settextcombine(__in_)~a9274f.md) — Sets text combine for a range.
- [`removeTextCombine(in:)`](removetextcombine(in_)~83d978.md) — Removes text combine from a range.
