---
title: "kCIAttributeTypeOpaqueColor"
path: /documentation/coreimage/kciattributetypeopaquecolor
url: https://developer.apple.com/documentation/coreimage/kciattributetypeopaquecolor
kind: var
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# kCIAttributeTypeOpaqueColor

*Global Variable*

A Core Image color ([`CIColor`](cicolor.md) object) that specifies red, green, and blue component values. Use this key for colors with no alpha component. If the key is not present, Core Image assumes color with alpha.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
let kCIAttributeTypeOpaqueColor: String
```

## See Also

### Constants

- [`kCIAttributeTypeGradient`](kciattributetypegradient.md) — An n-by-1 gradient image used to describe a color ramp.
- [`kCIAttributeTypeColor`](kciattributetypecolor.md) — A Core Image color ([`CIColor`](cicolor.md) object) that specifies red, green, and blue component values.
