---
title: "CTRunDelegateDeallocateCallback"
path: /documentation/coretext/ctrundelegatedeallocatecallback
url: https://developer.apple.com/documentation/coretext/ctrundelegatedeallocatecallback
kind: typealias
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTRunDelegateDeallocateCallback

*Type Alias*

Defines a pointer to a function that is invoked when a CTRunDelegate object is deallocated.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CTRunDelegateDeallocateCallback = (UnsafeMutableRawPointer) -> Void
```

## Parameters

- `refCon`: The reference-constant value supplied to the [`CTRunDelegateCreate(_:_:)`](ctrundelegatecreate(____)~59875a.md) function when the run delegate was created.

## Discussion

You would declare the deallocation function like this if you were to name it `MyDeallocationCallback`:

## See Also

### Callbacks

- [`CTRunDelegateGetAscentCallback`](ctrundelegategetascentcallback.md) — Defines a pointer to a function that determines typographic ascent of glyphs in the run.
- [`CTRunDelegateGetDescentCallback`](ctrundelegategetdescentcallback.md) — Defines a pointer to a function that determines typographic descent of glyphs in the run.
- [`CTRunDelegateGetWidthCallback`](ctrundelegategetwidthcallback.md) — Defines a pointer to a function that determines the typographic width of glyphs in the run.
