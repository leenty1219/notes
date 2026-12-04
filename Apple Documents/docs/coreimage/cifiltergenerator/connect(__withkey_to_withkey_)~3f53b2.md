---
title: "connect(_:withKey:to:withKey:)"
path: /documentation/coreimage/cifiltergenerator/connect(_:withkey:to:withkey:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/connect(_:withkey:to:withkey:)
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# connect(_:withKey:to:withKey:)

*Instance Method*

Adds an object to the filter chain.

**Availability:** macOS 10.5+

```swift
func connect(_ sourceObject: Any, withKey sourceKey: String?, to targetObject: Any, withKey targetKey: String)
```

## Parameters

- `sourceObject`: A [`CIFilter`](../cifilter-swift.class.md) object, a  [`CIImage`](../ciimage.md) object, or the path (an [`NSString`](../../foundation/nsstring.md) or [`NSURL`](../../foundation/nsurl.md) object) to an image.
- `sourceKey`: The key that specifies the source object. For example, if the source is the output image of a filter, pass the `outputImage` key. Pass `nil` if the source object is used directly.
- `targetObject`: The object to which the source object links.
- `targetKey`: The key that specifies the target for the source. For example, if you are connecting the source to the input image of a [`CIFilter`](../cifilter-swift.class.md) object, you would pass the `inputImage` key.

## See Also

### Connecting and Disconnecting Objects

- [`disconnectObject(_:withKey:to:withKey:)`](disconnectobject(__withkey_to_withkey_)~c1979c.md) — Removes the connection between two objects in the filter chain.
