---
title: "init(SCNMatrix4:)"
path: /documentation/foundation/nsvalue/init(scnmatrix4:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(scnmatrix4:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(SCNMatrix4:)

*Initializer*

Creates a value object that contains the specified SceneKit 4 x 4 matrix.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(SCNMatrix4 v: SCNMatrix4)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
init(scnMatrix4 v: SCNMatrix4)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
init(SCNMatrix4 v: SCNMatrix4)
```
*Platforms: macOS*

```swift
init(scnMatrix4 v: SCNMatrix4)
```
*Platforms: macOS*

## Parameters

- `v`: The value for the new object.

## Return Value

A new value object that contains the matrix information.

## See Also

### Related Documentation

- [`SCNMatrix4`](../../scenekit/scnmatrix4-swift.typealias.md) — A representation of a 4 x 4 matrix. *(deprecated)*

### Working with SceneKit Vector and Matrix Values

- [`init(SCNVector3:)`](init(scnvector3_)~0a5a4e.md) — Creates a value object that contains the specified three-element SceneKit vector.
- [`init(SCNVector4:)`](init(scnvector4_)~79a892.md) — Creates a value object that contains the specified four-element SceneKit vector.
- [`scnVector3Value`](scnvector3value.md) — The three-element Scene Kit vector representation of the value.
- [`scnVector4Value`](scnvector4value.md) — The four-element Scene Kit vector representation of the value.
- [`scnMatrix4Value`](scnmatrix4value.md) — The Scene Kit 4 x 4 matrix representation of the value.
