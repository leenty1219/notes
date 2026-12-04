---
title: "variationAxes"
path: /documentation/coregraphics/cgfont/variationaxes
url: https://developer.apple.com/documentation/coregraphics/cgfont/variationaxes
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# variationAxes

*Instance Property*

Returns an array of the variation axis dictionaries for a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var variationAxes: CFArray? { get }
```

## Discussion

A variation axis is a range included in a font by the font designer that allows a font to produce different type styles. Each variation axis dictionary contains key-value pairs that specify the variation axis name and the minimum, maximum, and default values for that variation axis.

## See Also

### Working with Variations

- [`copy(withVariations:)`](copy(withvariations_)~c9182c.md) — Creates a copy of a font using a variation specification dictionary.
- [`variations`](variations.md) — Returns the variation specification dictionary for a font.
- [Font Variation Axis Keys](../font-variation-axis-keys.md) — Keys used for a font variation axis dictionary.
