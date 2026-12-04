---
title: "removeRuby(in:)"
path: /documentation/avfoundation/avmutablecaption/removeruby(in:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/removeruby(in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# removeRuby(in:)

*Instance Method*

Removes ruby text from a range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func removeRuby(in range: NSRange)
```

## Parameters

- `range`: The range from which the system removes the ruby text.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`setRuby(_:in:)`](setruby(__in_)~2ec2e8.md) — Sets ruby text for a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`setTextCombine(_:in:)`](settextcombine(__in_)~a9274f.md) — Sets text combine for a range.
- [`removeTextCombine(in:)`](removetextcombine(in_)~83d978.md) — Removes text combine from a range.
