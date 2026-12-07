---
title: "init(cgRect:)"
path: /documentation/coreimage/civector/init(cgrect:)-3undj
url: https://developer.apple.com/documentation/coreimage/civector/init(cgrect:)-3undj
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 5.0+, visionOS 1.0+"
---

# init(cgRect:)

*Initializer*

Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 5.0+, visionOS 1.0+

```swift
convenience init(cgRect r: CGRect)
```

## Parameters

- `r`: The `CGRect` structure.

## Return Value

 An autoreleased [`CIVector`](../civector.md) object of length 4.

## Discussion

The `CGRect` structure’s `x`, `y`, `height` and `width` values are stored in the vector’s four values.

## See Also

### Creating a Vector

- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-59e4k~79e441.md) — Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](init(cgpoint_)-3mobm~4eff2e.md) — Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.
