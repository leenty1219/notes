---
title: "CTTypesetterSuggestLineBreak(_:_:_:)"
path: /documentation/coretext/cttypesettersuggestlinebreak(_:_:_:)
url: https://developer.apple.com/documentation/coretext/cttypesettersuggestlinebreak(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTypesetterSuggestLineBreak(_:_:_:)

*Function*

Suggests a contextual line breakpoint based on the width provided.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTypesetterSuggestLineBreak(_ typesetter: CTTypesetter, _ startIndex: CFIndex, _ width: Double) -> CFIndex
```

## Parameters

- `typesetter`: The typesetter that creates the line. This parameter is required and cannot be set to `NULL`.
- `startIndex`: The starting point for the line-break calculations. The break calculations include the character starting at `startIndex`.
- `width`: The requested line-break width.

## Return Value

A count of the characters from `startIndex` that would cause the line break. The value returned can be used to construct a character range for [`CTTypesetterCreateLine(_:_:)`](cttypesettercreateline(____)~45b1c9.md).

## Discussion

The line break can be triggered either by a hard-break character in the stream or by filling the specified width with characters. This function is equivalent to [`CTTypesetterSuggestLineBreakWithOffset(_:_:_:_:)`](cttypesettersuggestlinebreakwithoffset(________)~1afb72.md) with an offset of 0.0.

## See Also

### Breaking Lines

- [`CTTypesetterSuggestLineBreakWithOffset(_:_:_:_:)`](cttypesettersuggestlinebreakwithoffset(________)~1afb72.md) — Suggests a contextual line breakpoint based on the width provided and the specified offset.
- [`CTTypesetterSuggestClusterBreak(_:_:_:)`](cttypesettersuggestclusterbreak(______)~4e24f5.md) — Suggests a cluster line breakpoint based on the width provided.
- [`CTTypesetterSuggestClusterBreakWithOffset(_:_:_:_:)`](cttypesettersuggestclusterbreakwithoffset(________)~32ae81.md) — Suggests a cluster line breakpoint based on the specified width and line offset.
