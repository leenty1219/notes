---
title: "CTTypesetterSuggestLineBreakWithOffset(_:_:_:_:)"
path: /documentation/coretext/cttypesettersuggestlinebreakwithoffset(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/cttypesettersuggestlinebreakwithoffset(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTypesetterSuggestLineBreakWithOffset(_:_:_:_:)

*Function*

Suggests a contextual line breakpoint based on the width provided and the specified offset.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTypesetterSuggestLineBreakWithOffset(_ typesetter: CTTypesetter, _ startIndex: CFIndex, _ width: Double, _ offset: Double) -> CFIndex
```

## Parameters

- `typesetter`: The typesetter that creates the line. This parameter is required and cannot be set to `NULL`.
- `startIndex`: The starting point for the line-break calculations. The break calculations include the character starting at `startIndex`.
- `width`: The requested line-break width.
- `offset`: The line position offset.

## Return Value

A count of the characters from `startIndex` and `offset` that would cause the line break. The value returned can be used to construct a character range for [`CTTypesetterCreateLine(_:_:)`](cttypesettercreateline(____)~45b1c9.md).

## Discussion

The line break can be triggered either by a hard-break character in the stream or by filling the specified width with characters.

## See Also

### Breaking Lines

- [`CTTypesetterSuggestLineBreak(_:_:_:)`](cttypesettersuggestlinebreak(______)~03248c.md) — Suggests a contextual line breakpoint based on the width provided.
- [`CTTypesetterSuggestClusterBreak(_:_:_:)`](cttypesettersuggestclusterbreak(______)~4e24f5.md) — Suggests a cluster line breakpoint based on the width provided.
- [`CTTypesetterSuggestClusterBreakWithOffset(_:_:_:_:)`](cttypesettersuggestclusterbreakwithoffset(________)~32ae81.md) — Suggests a cluster line breakpoint based on the specified width and line offset.
