---
title: "imageVersion()"
path: /documentation/objectivec/nsobject-swift.class/imageversion()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imageversion()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageVersion()

*Instance Method*

Returns the version of the item.

**Availability:** macOS

```swift
func imageVersion() -> Int
```

## Return Value

The version of the item.

## Discussion

This method is optional. The receiver can return a new version to let the image browser know that it should not use its cache for the item.
