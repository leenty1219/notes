---
title: "selectedIndex"
path: /documentation/avfoundation/avcaptureindexpicker/selectedindex
url: https://developer.apple.com/documentation/avfoundation/avcaptureindexpicker/selectedindex
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# selectedIndex

*Instance Property*

The currently selected index.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var selectedIndex: Int { get set }
```

## Discussion

The default value is `0`. You can only set a value that’s greater than or equal to `0` and less than [`numberOfIndexes`](numberofindexes.md).

> **Important**
>
>  Only modify the selected index from the same dispatch queue that you specified in the control’s [`setActionQueue:action:`](../avcaptureslider/setactionqueue_action_~ec14dc.md) method.

## See Also

### Accessing the control value

- [`numberOfIndexes`](numberofindexes.md) — The number of index values the control provides.
