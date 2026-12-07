---
title: "CTFramesetterCreateWithAttributedString(_:)"
path: /documentation/coretext/ctframesettercreatewithattributedstring(_:)
url: https://developer.apple.com/documentation/coretext/ctframesettercreatewithattributedstring(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFramesetterCreateWithAttributedString(_:)

*Function*

Creates an immutable framesetter object from an attributed string.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFramesetterCreateWithAttributedString(_ attrString: CFAttributedString) -> CTFramesetter
```

## Parameters

- `attrString`: The attributed string for constructing the framesetter object.

## Return Value

A reference to a framesetter object if the call is successful; otherwise, `NULL`.

## Discussion

Use the framesetter object to create and fill text frames with the [`CTFramesetterCreateFrame(_:_:_:_:)`](ctframesettercreateframe(________)~2835be.md) call.

> **Note**
>
>  By default, the text system doesn’t typeset text that requires an unreasonable amount of effort. To create a framesetter that supports typesetting text regardless of the amount of effort necessary, create a [`CTTypesetter`](cttypesetter.md) with the [`kCTTypesetterOptionAllowUnboundedLayout`](kcttypesetteroptionallowunboundedlayout.md) option set to [`kCFBooleanTrue`](../corefoundation/kcfbooleantrue.md), then use [`CTFramesetterCreateWithTypesetter(_:)`](ctframesettercreatewithtypesetter(__)~a3920b.md) instead.

## See Also

### Creating a Framesetter

- [`CTFramesetterCreateWithTypesetter(_:)`](ctframesettercreatewithtypesetter(__)~a3920b.md) — Creates a framesetter directly from a typesetter.
