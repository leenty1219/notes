---
title: "decodeNXColor"
path: /documentation/foundation/nscoder/decodenxcolor
url: https://developer.apple.com/documentation/foundation/nscoder/decodenxcolor
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.9)"
---

# decodeNXColor

*Instance Method*

Decodes a color structure from NEXTSTEP Release 3 or earlier.

**Availability:** macOS 10.0+ (deprecated 10.9)

```occ
- (NSColor *) decodeNXColor;
```

## Return Value

An autoreleased `NSColor` object. Returns `nil` if the archived color is invalid.

## Discussion

This method does not have a matching method for encoding an `NXColor` structure. Encode an `NSColor` object instead.

`NXColor`, a type that dates from pre-OpenStep versions of NEXTSTEP, was a `struct`. Its replacement, `NSColor`, is a class. The difficulties of converting from a `struct` to a class require a special method like [`decodeNXColor`](decodenxcolor.md).

The [`decodeNXColor`](decodenxcolor.md) method becomes part of the `NSCoder` class only for apps that use AppKit.
