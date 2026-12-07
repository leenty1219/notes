---
title: "vectorWithString:"
path: /documentation/coreimage/civector/vectorwithstring:
url: https://developer.apple.com/documentation/coreimage/civector/vectorwithstring:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# vectorWithString:

*Type Method*

Create a Core Image vector object with values provided in a string representation.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (instancetype) vectorWithString:(NSString *) representation;
```

## Parameters

- `representation`: A string that is in one of the formats returned by the `stringRepresentation` method.

## Return Value

 An autoreleased [`CIVector`](../civector.md) object.

## See Also

### Creating a Vector

- [`vectorWithValues:count:`](vectorwithvalues_count_~439c19.md) — Create a Core Image vector object that is initialized with the specified values.
- [`vectorWithX:`](vectorwithx_~097776.md) — Create a Core Image vector object that is initialized with one value.
- [`vectorWithX:Y:`](vectorwithx_y_~658ae9.md) — Create a Core Image vector object that is initialized with two values.
- [`vectorWithX:Y:Z:`](vectorwithx_y_z_~b3753d.md) — Create a Core Image vector object that is initialized with three values.
- [`vectorWithX:Y:Z:W:`](vectorwithx_y_z_w_~aa5fc6.md) — Create a Core Image vector object that is initialized with four values.
- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-59e4k~79e441.md) — Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](init(cgpoint_)-3mobm~4eff2e.md) — Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-3undj~faf9ca.md) — Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.
