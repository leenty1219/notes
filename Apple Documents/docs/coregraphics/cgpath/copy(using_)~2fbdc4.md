---
title: "copy(using:)"
path: /documentation/coregraphics/cgpath/copy(using:)
url: https://developer.apple.com/documentation/coregraphics/cgpath/copy(using:)
kind: method
module: Core Graphics
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# copy(using:)

*Instance Method*

Creates an immutable copy of a graphics path transformed by a transformation matrix.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func copy(using transform: UnsafePointer<CGAffineTransform>?) -> CGPath?
```

## Parameters

- `transform`: A pointer to an affine transformation matrix, or `NULL` if no transformation is needed. If specified, Core Graphics applies the transformation to all elements of the new path.

## Return Value

A new, immutable copy of the path. You are responsible for releasing this object.

## See Also

### Copying a Graphics Path

- [`copy()`](copy().md) — Creates an immutable copy of a graphics path.
- [`copy(dashingWithPhase:lengths:transform:)`](copy(dashingwithphase_lengths_transform_)~452314.md) — Returns a new path equivalent to the results of drawing the path with a dashed stroke.
- [`copy(strokingWithWidth:lineCap:lineJoin:miterLimit:transform:)`](copy(strokingwithwidth_linecap_linejoin_miterlimit_transform_)~b936db.md) — Returns a new path equivalent to the results of drawing the path with a solid stroke.
- [`mutableCopy()`](mutablecopy().md) — Creates a mutable copy of an existing graphics path.
- [`mutableCopy(using:)`](mutablecopy(using_)~f43718.md) — Creates a mutable copy of a graphics path transformed by a transformation matrix.
