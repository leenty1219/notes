---
title: "init(SCNVector3:)"
path: /documentation/foundation/nsvalue/init(scnvector3:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(scnvector3:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(SCNVector3:)

*Initializer*

Creates a value object that contains the specified three-element SceneKit vector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(SCNVector3 v: SCNVector3)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
init(scnVector3 v: SCNVector3)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `v`: The value for the new object.

## Return Value

A new value object that contains the vector information.

## See Also

### Related Documentation

- [`SCNVector3`](../../scenekit/scnvector3.md) — A representation of a three-component vector. *(deprecated)*

### Working with SceneKit Vector and Matrix Values

- [`init(SCNVector4:)`](init(scnvector4_)~79a892.md) — Creates a value object that contains the specified four-element SceneKit vector.
- [`init(SCNMatrix4:)`](init(scnmatrix4_)~a9c2a0.md) — Creates a value object that contains the specified SceneKit 4 x 4 matrix.
- [`scnVector3Value`](scnvector3value.md) — The three-element Scene Kit vector representation of the value.
- [`scnVector4Value`](scnvector4value.md) — The four-element Scene Kit vector representation of the value.
- [`scnMatrix4Value`](scnmatrix4value.md) — The Scene Kit 4 x 4 matrix representation of the value.
