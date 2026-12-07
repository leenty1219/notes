---
title: "init(cgAffineTransform:)"
path: /documentation/coreimage/civector/init(cgaffinetransform:)-59e4k
url: https://developer.apple.com/documentation/coreimage/civector/init(cgaffinetransform:)-59e4k
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 5.0+, visionOS 1.0+"
---

# init(cgAffineTransform:)

*Initializer*

Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 5.0+, visionOS 1.0+

```swift
convenience init(cgAffineTransform t: CGAffineTransform)
```

## Parameters

- `t`: The `CGAffineTransform` structure.

## Return Value

 An autoreleased [`CIVector`](../civector.md) object of length 6.

## Discussion

The `CGAffineTransform` structure’s `a`, `b`, `c`, `d`, `tx` and `ty` values are stored in the vector’s six values.

## See Also

### Creating a Vector

- [`init(cgPoint:)`](init(cgpoint_)-3mobm~4eff2e.md) — Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-3undj~faf9ca.md) — Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.
