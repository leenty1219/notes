---
title: "disconnectObject(_:withKey:to:withKey:)"
path: /documentation/coreimage/cifiltergenerator/disconnectobject(_:withkey:to:withkey:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/disconnectobject(_:withkey:to:withkey:)
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# disconnectObject(_:withKey:to:withKey:)

*Instance Method*

Removes the connection between two objects in the filter chain.

**Availability:** macOS 10.5+

```swift
func disconnectObject(_ sourceObject: Any, withKey sourceKey: String, to targetObject: Any, withKey targetKey: String)
```

## Parameters

- `sourceObject`: A [`CIFilter`](../cifilter-swift.class.md) object, a  [`CIImage`](../ciimage.md) object, or the path (an [`NSString`](../../foundation/nsstring.md) or [`NSURL`](../../foundation/nsurl.md) object) to an image.
- `sourceKey`: The key that specifies the source object. Pass `nil` if the source object is used directly.
- `targetObject`: The object from which you want to disconnect the source object.
- `targetKey`: The key that specifies the target that the source object is currently connected to.

## See Also

### Connecting and Disconnecting Objects

- [`connect(_:withKey:to:withKey:)`](connect(__withkey_to_withkey_)~3f53b2.md) — Adds an object to the filter chain.
