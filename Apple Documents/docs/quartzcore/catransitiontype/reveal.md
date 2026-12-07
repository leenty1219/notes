---
title: "reveal"
path: /documentation/quartzcore/catransitiontype/reveal
url: https://developer.apple.com/documentation/quartzcore/catransitiontype/reveal
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# reveal

*Type Property*

The layer’s content is revealed gradually in the direction specified by the transition subtype.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
static let reveal: CATransitionType
```

## Discussion

The [Common Transition Subtypes](../common-transition-subtypes.md) are used with this transition.

## See Also

### Constants

- [`fade`](fade.md) — The layer’s content fades as it becomes visible or hidden.
- [`moveIn`](movein.md) — The layer’s content slides into place over any existing content.
- [`push`](push.md) — The layer’s content pushes any existing content as it slides into place.
