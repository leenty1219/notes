---
title: "removeTextCombine(in:)"
path: /documentation/avfoundation/avmutablecaption/removetextcombine(in:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/removetextcombine(in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# removeTextCombine(in:)

*Instance Method*

Removes text combine from a range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func removeTextCombine(in range: NSRange)
```

## Parameters

- `range`: The range from which the system removes text combine.

## See Also

### Configuring advanced typography

- [`AVCaption.Ruby`](../avcaption/ruby.md) — An object that presents ruby characters.
- [`setRuby(_:in:)`](setruby(__in_)~2ec2e8.md) — Sets ruby text for a range.
- [`removeRuby(in:)`](removeruby(in_)~20b35c.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](../avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`setTextCombine(_:in:)`](settextcombine(__in_)~a9274f.md) — Sets text combine for a range.
