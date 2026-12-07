---
title: "textColor(at:)"
path: /documentation/avfoundation/avcaption/textcolor(at:)
url: https://developer.apple.com/documentation/avfoundation/avcaption/textcolor(at:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# textColor(at:)

*Instance Method*

Returns the text color at the index position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func textColor(at index: String.Index) -> (CGColor?, Range<String.Index>)
```

## Parameters

- `index`: A character position in the caption text.

## Return Value

A tuple that contains the text color and range to which it applies.

## See Also

### Accessing colors

- [`backgroundColor(at:)`](backgroundcolor(at_)~79031d.md) — Returns the background color at the index position.
