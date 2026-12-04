---
title: "backgroundColor(at:)"
path: /documentation/avfoundation/avcaption/backgroundcolor(at:)
url: https://developer.apple.com/documentation/avfoundation/avcaption/backgroundcolor(at:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# backgroundColor(at:)

*Instance Method*

Returns the background color at the index position.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
@nonobjc func backgroundColor(at index: String.Index) -> (CGColor?, Range<String.Index>)
```

## Parameters

- `index`: A character position in the caption text.

## Return Value

A tuple that contains the background color and range to which it applies.

## See Also

### Accessing colors

- [`textColor(at:)`](textcolor(at_)~6a870a.md) — Returns the text color at the index position.
