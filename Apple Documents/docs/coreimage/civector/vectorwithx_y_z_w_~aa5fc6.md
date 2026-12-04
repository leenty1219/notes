---
title: "vectorWithX:Y:Z:W:"
path: /documentation/coreimage/civector/vectorwithx:y:z:w:
url: https://developer.apple.com/documentation/coreimage/civector/vectorwithx:y:z:w:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# vectorWithX:Y:Z:W:

*Type Method*

Create a Core Image vector object that is initialized with four values.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (instancetype) vectorWithX:(CGFloat) x Y:(CGFloat) y Z:(CGFloat) z W:(CGFloat) w;
```

## Parameters

- `x`: The value for the first position in the vector.
- `y`: The value for the second position in the vector.
- `z`: The value for the third position in the vector.
- `w`: The value for the forth position in the vector.

## Return Value

 An autoreleased [`CIVector`](../civector.md) object of length 4.

## See Also

### Creating a Vector

- [`vectorWithValues:count:`](vectorwithvalues_count_~439c19.md) — Create a Core Image vector object that is initialized with the specified values.
- [`vectorWithX:`](vectorwithx_~097776.md) — Create a Core Image vector object that is initialized with one value.
- [`vectorWithX:Y:`](vectorwithx_y_~658ae9.md) — Create a Core Image vector object that is initialized with two values.
- [`vectorWithX:Y:Z:`](vectorwithx_y_z_~b3753d.md) — Create a Core Image vector object that is initialized with three values.
- [`vectorWithString:`](vectorwithstring_~e92b9f.md) — Create a Core Image vector object with values provided in a string representation.
- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-59e4k~79e441.md) — Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](init(cgpoint_)-3mobm~4eff2e.md) — Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-3undj~faf9ca.md) — Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.
