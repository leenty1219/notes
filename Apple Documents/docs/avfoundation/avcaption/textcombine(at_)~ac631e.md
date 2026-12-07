---
title: "textCombine(at:)"
path: /documentation/avfoundation/avcaption/textcombine(at:)
url: https://developer.apple.com/documentation/avfoundation/avcaption/textcombine(at:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# textCombine(at:)

*Instance Method*

Returns the text combine at the index position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func textCombine(at index: String.Index) -> (AVCaption.TextCombine, Range<String.Index>)
```

## Parameters

- `index`: A character position in the caption text.

## Return Value

A tuple that contains the text combine color and range to which it applies.

## See Also

### Accessing advanced typography

- [`ruby(at:)`](ruby(at_)~0f82d5.md) — Returns the ruby text at the index position.
- [`AVCaption.Ruby`](ruby.md) — An object that presents ruby characters.
- [`AVCaption.TextCombine`](textcombine.md) — The caption’s supported rendering policy options.
