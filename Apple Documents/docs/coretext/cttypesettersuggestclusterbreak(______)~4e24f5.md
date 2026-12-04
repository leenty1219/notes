---
title: "CTTypesetterSuggestClusterBreak(_:_:_:)"
path: /documentation/coretext/cttypesettersuggestclusterbreak(_:_:_:)
url: https://developer.apple.com/documentation/coretext/cttypesettersuggestclusterbreak(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTypesetterSuggestClusterBreak(_:_:_:)

*Function*

Suggests a cluster line breakpoint based on the width provided.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTypesetterSuggestClusterBreak(_ typesetter: CTTypesetter, _ startIndex: CFIndex, _ width: Double) -> CFIndex
```

## Parameters

- `typesetter`: The typesetter that creates the line. This parameter is required and cannot be set to `NULL`.
- `startIndex`: The starting point for the typographic cluster-break calculations. The break calculations include the character starting at `startIndex`.
- `width`: The requested typographic cluster-break width.

## Return Value

A count of the characters from `startIndex` that would cause the cluster break. The value returned can be used to construct a character range for [`CTTypesetterCreateLine(_:_:)`](cttypesettercreateline(____)~45b1c9.md).

## Discussion

This cluster break is similar to a character break, except that it does not break apart linguistic clusters. No other contextual analysis is done. This can be used by the caller to implement a different line-breaking scheme, such as hyphenation. A typographic cluster break can also be triggered by a hard-break character in the stream. This function is equivalent to [`CTTypesetterSuggestClusterBreakWithOffset(_:_:_:_:)`](cttypesettersuggestclusterbreakwithoffset(________)~32ae81.md) with an offset of 0.0.

## See Also

### Breaking Lines

- [`CTTypesetterSuggestLineBreak(_:_:_:)`](cttypesettersuggestlinebreak(______)~03248c.md) — Suggests a contextual line breakpoint based on the width provided.
- [`CTTypesetterSuggestLineBreakWithOffset(_:_:_:_:)`](cttypesettersuggestlinebreakwithoffset(________)~1afb72.md) — Suggests a contextual line breakpoint based on the width provided and the specified offset.
- [`CTTypesetterSuggestClusterBreakWithOffset(_:_:_:_:)`](cttypesettersuggestclusterbreakwithoffset(________)~32ae81.md) — Suggests a cluster line breakpoint based on the specified width and line offset.
