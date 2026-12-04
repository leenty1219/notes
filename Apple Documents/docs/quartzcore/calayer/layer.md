---
title: "layer"
path: /documentation/quartzcore/calayer/layer
url: https://developer.apple.com/documentation/quartzcore/calayer/layer
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# layer

*Type Method*

Creates and returns an instance of the layer object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) layer;
```

## Return Value

The initialized layer object or `nil` if initialization was not successful.

## Discussion

If you subclass `CALayer`, you may override this method and use it to provide an instance of your specific subclass.

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)

### Creating a layer

- [`init()`](init().md) — Returns an initialized `CALayer` object.
- [`init(layer:)`](init(layer_)~b3be39.md) — Override to copy or initialize custom fields of the specified layer.
- [`init(remoteClientId:)`](init(remoteclientid_)~458309.md) — Initializes a layer with a remote client ID.
