---
title: "CTLineGetTypographicBounds(_:_:_:_:)"
path: /documentation/coretext/ctlinegettypographicbounds(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctlinegettypographicbounds(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineGetTypographicBounds(_:_:_:_:)

*Function*

Calculates the typographic bounds of a line.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineGetTypographicBounds(_ line: CTLine, _ ascent: UnsafeMutablePointer<CGFloat>?, _ descent: UnsafeMutablePointer<CGFloat>?, _ leading: UnsafeMutablePointer<CGFloat>?) -> Double
```

## Parameters

- `line`: The line whose typographic bounds are calculated.
- `ascent`: On output, the ascent of the line. This parameter can be set to `NULL` if not needed.
- `descent`: On output, the descent of the line. This parameter can be set to `NULL` if not needed.
- `leading`: On output, the leading of the line. This parameter can be set to `NULL` if not needed.

## Return Value

The typographic width of the line. If the line is invalid, this function returns `0`.

## See Also

### Measuring Lines

- [`CTLineGetImageBounds(_:_:)`](ctlinegetimagebounds(____)~950a40.md) — Calculates the image bounds for a line.
- [`CTLineGetTrailingWhitespaceWidth(_:)`](ctlinegettrailingwhitespacewidth(__)~2719f3.md) — Returns the trailing whitespace width for a line.
