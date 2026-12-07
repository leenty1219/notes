---
title: "imageRepresentation()"
path: /documentation/objectivec/nsobject-swift.class/imagerepresentation()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imagerepresentation()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageRepresentation()

*Instance Method*

Returns the image to display.

**Availability:** macOS

```swift
func imageRepresentation() -> Any!
```

## Return Value

The image to display; can return `nil` if the item has no image to display.

## Discussion

Your data source must implement this method. This method  is called frequently, so the receiver should cache the returned instance.
