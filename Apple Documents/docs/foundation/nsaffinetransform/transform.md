---
title: "transform"
path: /documentation/foundation/nsaffinetransform/transform
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/transform
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# transform

*Type Method*

Creates a new affine transform initialized to the identity matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
+ (NSAffineTransform *) transform;
```

## Return Value

A new identity transform object. This matrix transforms any point to the same point.

## See Also

### Related Documentation

- [Cocoa Drawing Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CocoaDrawingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40003290)

### Creating an Affine Transform

- [`init()`](init().md) — Initializes an affine transform matrix to the identity matrix.
- [`init(transform:)`](init(transform_)~b868c1.md) — Initializes the receiver’s matrix using another transform object.
