---
title: "imageUID()"
path: /documentation/objectivec/nsobject-swift.class/imageuid()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/imageuid()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# imageUID()

*Instance Method*

Returns a unique string that identifies the data source item.

**Availability:** macOS

```swift
func imageUID() -> String!
```

## Return Value

The string that identifies the data source item

## Discussion

Your data source must implement this method. The image browser view uses this identifier to associate the data source item and  its cache.
