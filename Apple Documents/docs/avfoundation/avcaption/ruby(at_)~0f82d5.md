---
title: "ruby(at:)"
path: /documentation/avfoundation/avcaption/ruby(at:)
url: https://developer.apple.com/documentation/avfoundation/avcaption/ruby(at:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# ruby(at:)

*Instance Method*

Returns the ruby text at the index position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func ruby(at index: String.Index) -> (AVCaption.Ruby?, Range<String.Index>)
```

## Parameters

- `index`: A character position in the caption text.

## Return Value

A tuple that contains the ruby text and range to which it applies.

## See Also

### Accessing advanced typography

- [`AVCaption.Ruby`](ruby.md) — An object that presents ruby characters.
- [`textCombine(at:)`](textcombine(at_)~ac631e.md) — Returns the text combine at the index position.
- [`AVCaption.TextCombine`](textcombine.md) — The caption’s supported rendering policy options.
