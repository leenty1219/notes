---
title: "endProgress"
path: /documentation/quartzcore/catransition/endprogress
url: https://developer.apple.com/documentation/quartzcore/catransition/endprogress
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# endProgress

*Instance Property*

Indicates the end point of the receiver as a fraction of the entire transition.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var endProgress: Float { get set }
```

## Discussion

The value must be greater than or equal to [`startProgress`](startprogress.md), and not greater than 1.0.  If `endProgress` is less than [`startProgress`](startprogress.md) the behavior is undefined. The default value is 1.0.

## See Also

### Transition start and end point

- [`startProgress`](startprogress.md) — Indicates the start point of the receiver as a fraction of the entire transition.
