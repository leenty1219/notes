---
title: "CTRunDelegateGetWidthCallback"
path: /documentation/coretext/ctrundelegategetwidthcallback
url: https://developer.apple.com/documentation/coretext/ctrundelegategetwidthcallback
kind: typealias
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTRunDelegateGetWidthCallback

*Type Alias*

Defines a pointer to a function that determines the typographic width of glyphs in the run.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CTRunDelegateGetWidthCallback = (UnsafeMutableRawPointer) -> CGFloat
```

## Parameters

- `refCon`: The reference-constant value supplied to the [`CTRunDelegateCreate(_:_:)`](ctrundelegatecreate(____)~59875a.md) function when the run delegate was created.

## Return Value

The typographic width of glyphs in the run associated with the run delegate.  A value of 0.0 indicates that the glyphs should not be drawn.

## Discussion

You would declare the get-width function like this if you were to name it `MyGetWidthCallback`:

## See Also

### Callbacks

- [`CTRunDelegateGetAscentCallback`](ctrundelegategetascentcallback.md) — Defines a pointer to a function that determines typographic ascent of glyphs in the run.
- [`CTRunDelegateGetDescentCallback`](ctrundelegategetdescentcallback.md) — Defines a pointer to a function that determines typographic descent of glyphs in the run.
- [`CTRunDelegateDeallocateCallback`](ctrundelegatedeallocatecallback.md) — Defines a pointer to a function that is invoked when a CTRunDelegate object is deallocated.
