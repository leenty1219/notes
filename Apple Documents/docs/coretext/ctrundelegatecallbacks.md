---
title: "CTRunDelegateCallbacks"
path: /documentation/coretext/ctrundelegatecallbacks
url: https://developer.apple.com/documentation/coretext/ctrundelegatecallbacks
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTRunDelegateCallbacks

*Structure*

A structure holding pointers to callbacks implemented by the run delegate.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTRunDelegateCallbacks
```

## Overview

You pass in a pointer to this structure when you create a CTRunDelegate object with the [`CTRunDelegateCreate(_:_:)`](ctrundelegatecreate(____)~59875a.md) function. The callbacks defined in this structure are provided by the owner of a run delegate and are used to modify glyph metrics during layout. The values returned by the delegate are applied to each glyph in the run or runs corresponding to the attribute containing that delegate.

See [`CTRunDelegate`](ctrundelegate.md) for a discussion of the function-pointer types associated with these callbacks.

## Topics

### Initializers

- [`init(version:dealloc:getAscent:getDescent:getWidth:)`](ctrundelegatecallbacks/init(version_dealloc_getascent_getdescent_getwidth_)~fa670d.md)

### Instance Properties

- [`dealloc`](ctrundelegatecallbacks/dealloc.md) — The callback invoked when the retain count of a CTRunDelegate reaches 0 and the CTRunDelegate is deallocated. This callback may be `NULL`.
- [`getAscent`](ctrundelegatecallbacks/getascent.md) — The callback invoked to request the run delegate to determine and return the typographic ascent of glyphs in the run. This callback may be `NULL`, which is equivalent to a `getAscent` callback that always returns 0.
- [`getDescent`](ctrundelegatecallbacks/getdescent.md) — The callback invoked to request the run delegate to determine and return the typographic descent of glyphs in the run. This callback may be `NULL`, which is equivalent to a `getDescent` callback that always returns 0.
- [`getWidth`](ctrundelegatecallbacks/getwidth.md) — The callback invoked to request the run delegate to determine and return the typographic width of glyphs in the run. This callback may be `NULL`, which is equivalent to a `getWidth` callback that always returns 0.
- [`version`](ctrundelegatecallbacks/version.md) — The version number of the callbacks being passed in as a parameter to [`CTRunDelegateCreate(_:_:)`](ctrundelegatecreate(____)~59875a.md). The initial version is [`kCTRunDelegateVersion1`](kctrundelegateversion1.md).

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
