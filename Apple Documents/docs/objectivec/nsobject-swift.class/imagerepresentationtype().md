---
title: "imageRepresentationType()"
path: /documentation/objectivec/nsobject-swift.class/imagerepresentationtype()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagerepresentationtype()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageRepresentationType()

*Instance Method*

Returns the representation type of the image to display.

**Availability:** macOS

```swift
func imageRepresentationType() -> String!
```

## Return Value

A string that specifies the image representation type. The string can be any of the constants defined in [Image Representation Types](../../quartz/image-representation-types.md).

## Discussion

Your data source must implement this method.
