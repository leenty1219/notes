---
title: "init(transform:)"
path: /documentation/foundation/nsaffinetransform/init(transform:)
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/init(transform:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(transform:)

*Initializer*

Initializes the receiver’s matrix using another transform object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
convenience init(transform: NSAffineTransform)
```
*Platforms: Mac Catalyst*

```swift
convenience init(transform: AffineTransform)
```
*Platforms: macOS*

## Parameters

- `transform`: The transform object whose matrix values should be copied to this object.

## Return Value

A new transform object initialized with the matrix values of `aTransform`.

## See Also

### Creating an Affine Transform

- [`init()`](init().md) — Initializes an affine transform matrix to the identity matrix.
