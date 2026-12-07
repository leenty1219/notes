---
title: "copy()"
path: /documentation/coregraphics/cgpath/copy()
url: https://developer.apple.com/documentation/coregraphics/cgpath/copy()
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# copy()

*Instance Method*

Creates an immutable copy of a graphics path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func copy() -> CGPath?
```

## Return Value

A new, immutable copy of the specified path. You are responsible for releasing this object.

## See Also

### Copying a Graphics Path

- [`copy(using:)`](copy(using_)~2fbdc4.md) — Creates an immutable copy of a graphics path transformed by a transformation matrix.
- [`copy(dashingWithPhase:lengths:transform:)`](copy(dashingwithphase_lengths_transform_)~452314.md) — Returns a new path equivalent to the results of drawing the path with a dashed stroke.
- [`copy(strokingWithWidth:lineCap:lineJoin:miterLimit:transform:)`](copy(strokingwithwidth_linecap_linejoin_miterlimit_transform_)~b936db.md) — Returns a new path equivalent to the results of drawing the path with a solid stroke.
- [`mutableCopy()`](mutablecopy().md) — Creates a mutable copy of an existing graphics path.
- [`mutableCopy(using:)`](mutablecopy(using_)~f43718.md) — Creates a mutable copy of a graphics path transformed by a transformation matrix.
