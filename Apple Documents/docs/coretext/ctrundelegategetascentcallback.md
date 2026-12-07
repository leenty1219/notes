---
title: "CTRunDelegateGetAscentCallback"
path: /documentation/coretext/ctrundelegategetascentcallback
url: https://developer.apple.com/documentation/coretext/ctrundelegategetascentcallback
kind: typealias
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTRunDelegateGetAscentCallback

*Type Alias*

Defines a pointer to a function that determines typographic ascent of glyphs in the run.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CTRunDelegateGetAscentCallback = (UnsafeMutableRawPointer) -> CGFloat
```

## Parameters

- `refCon`: The reference-constant value supplied to the [`CTRunDelegateCreate(_:_:)`](ctrundelegatecreate(____)~59875a.md) function when the run delegate was created.

## Return Value

The typographic ascent of glyphs in the run associated with the run delegate.

## Discussion

You would declare the get-ascent function like this if you were to name it `MyGetAscentCallback`:

## See Also

### Callbacks

- [`CTRunDelegateGetDescentCallback`](ctrundelegategetdescentcallback.md) — Defines a pointer to a function that determines typographic descent of glyphs in the run.
- [`CTRunDelegateGetWidthCallback`](ctrundelegategetwidthcallback.md) — Defines a pointer to a function that determines the typographic width of glyphs in the run.
- [`CTRunDelegateDeallocateCallback`](ctrundelegatedeallocatecallback.md) — Defines a pointer to a function that is invoked when a CTRunDelegate object is deallocated.
