---
title: "init(cgPoint:)"
path: /documentation/coreimage/civector/init(cgpoint:)-3mobm
url: https://developer.apple.com/documentation/coreimage/civector/init(cgpoint:)-3mobm
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 5.0+, visionOS 1.0+"
---

# init(cgPoint:)

*Initializer*

Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 5.0+, visionOS 1.0+

```swift
convenience init(cgPoint p: CGPoint)
```

## Parameters

- `p`: The `CGPoint` structure.

## Return Value

 An autoreleased [`CIVector`](../civector.md) object of length 2.

## Discussion

The `CGRect` structure’s `y` and `y` values are stored in the vector’s two values.

## See Also

### Creating a Vector

- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-59e4k~79e441.md) — Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.
- [`init(cgRect:)`](init(cgrect_)-3undj~faf9ca.md) — Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.
