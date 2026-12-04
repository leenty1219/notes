---
title: "typeID"
path: /documentation/coregraphics/cglayer/typeid
url: https://developer.apple.com/documentation/coregraphics/cglayer/typeid
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# typeID

*Type Property*

Returns the unique type identifier used for [`CGLayer`](../cglayer.md) objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class var typeID: CFTypeID { get }
```

## Discussion

A type identifier is an integer that identifies the opaque type to which a Core Foundation object belongs. You use type IDs in various contexts, such as when you are operating on heterogeneous collections.
