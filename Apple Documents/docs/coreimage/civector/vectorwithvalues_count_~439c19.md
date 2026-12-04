---
title: "vectorWithValues:count:"
path: /documentation/coreimage/civector/vectorwithvalues:count:
url: https://developer.apple.com/documentation/coreimage/civector/vectorwithvalues:count:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# vectorWithValues:count:

*Type Method*

Create a Core Image vector object that is initialized with the specified values.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (instancetype) vectorWithValues:(const CGFloat *) values count:(size_t) count;
```

## Parameters

- `values`: The pointer `CGFloat` values to initialize the vector with.
- `count`: The number of `CGFloats` specified by the `values` parameter.

## Return Value

 An autoreleased [`CIVector`](../civector.md) object of length `count`.

## See Also

### Creating a Vector

- [`vectorWithX:`](vectorwithx_~097776.md) — Create a Core Image vector object that is initialized with one value.
- [`vectorWithX:Y:`](vectorwithx_y_~658ae9.md) — Create a Core Image vector object that is initialized with two values.
- [`vectorWithX:Y:Z:`](vectorwithx_y_z_~b3753d.md) — Create a Core Image vector object that is initialized with three values.
- [`vectorWithX:Y:Z:W:`](vectorwithx_y_z_w_~aa5fc6.md) — Create a Core Image vector object that is initialized with four values.
- [`vectorWithString:`](vectorwithstring_~e92b9f.md) — Create a Core Image vector object with values provided in a string representation.
- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-59e4k~79e441.md) — Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](init(cgpoint_)-3mobm~4eff2e.md) — Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-3undj~faf9ca.md) — Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.
