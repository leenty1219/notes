---
title: "allowsNextDrawableTimeout"
path: /documentation/quartzcore/cametallayer/allowsnextdrawabletimeout
url: https://developer.apple.com/documentation/quartzcore/cametallayer/allowsnextdrawabletimeout
kind: property
module: Core Animation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# allowsNextDrawableTimeout

*Instance Property*

A Boolean value that determines whether requests for a new buffer expire if the system can’t satisfy them.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var allowsNextDrawableTimeout: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the [`nextDrawable()`](nextdrawable().md) method returns [`nil`](../../objectivec/nil-227m0.md) if it can’t provide a drawable object within one second. If [`false`](../../swift/false.md), the [`nextDrawable()`](nextdrawable().md) method waits indefinitely for a drawable to become available.

The default value is [`true`](../../swift/true.md).

## See Also

### Obtaining a Metal Drawable

- [`nextDrawable()`](nextdrawable().md) — Waits until a Metal drawable is available, and then returns it.
- [`maximumDrawableCount`](maximumdrawablecount.md) — The number of Metal drawables in the resource pool managed by Core Animation.
