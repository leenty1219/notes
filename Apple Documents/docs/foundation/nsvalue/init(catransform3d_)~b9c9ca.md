---
title: "init(CATransform3D:)"
path: /documentation/foundation/nsvalue/init(catransform3d:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(catransform3d:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# init(CATransform3D:)

*Initializer*

Creates a new value object containing the specified CoreAnimation transform structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
init(CATransform3D t: CATransform3D)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
init(caTransform3D t: CATransform3D)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `t`: The value for the new object.

## Return Value

A new value object that contains the transform information.

## See Also

### Related Documentation

- [`CATransform3D`](../../quartzcore/catransform3d.md) — The standard transform matrix used throughout Core Animation.

### Working with CoreAnimation Transform Values

- [`caTransform3DValue`](catransform3dvalue.md) — The CoreAnimation transform structure representation of the value.
