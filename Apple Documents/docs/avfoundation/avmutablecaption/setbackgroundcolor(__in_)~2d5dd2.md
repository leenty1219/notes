---
title: "setBackgroundColor(_:in:)"
path: /documentation/avfoundation/avmutablecaption/setbackgroundcolor(_:in:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption/setbackgroundcolor(_:in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# setBackgroundColor(_:in:)

*Instance Method*

Sets the background color for a range of text.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func setBackgroundColor(_ backgroundColor: CGColor, in range: NSRange)
```

## Parameters

- `backgroundColor`: The background color.
- `range`: The range to which this background color applies.

## See Also

### Configuring colors

- [`setTextColor(_:in:)`](settextcolor(__in_)~cb1742.md) — Sets the text color for a range of text.
- [`removeTextColor(in:)`](removetextcolor(in_)~aee736.md) — Removes the text color for a range of text.
- [`removeBackgroundColor(in:)`](removebackgroundcolor(in_)~67a0f9.md) — Removes a background color from a range of text.
