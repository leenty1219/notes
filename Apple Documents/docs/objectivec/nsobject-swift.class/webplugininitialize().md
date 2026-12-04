---
title: "webPlugInInitialize()"
path: /documentation/objectivec/nsobject-swift.class/webplugininitialize()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webplugininitialize()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# webPlugInInitialize()

*Instance Method*

Initializes the plug-in.

**Availability:** macOS

```swift
func webPlugInInitialize()
```

## Discussion

Tells the plug-in to perform one-time initialization. This method must be called only once per instance of the plug-in object, before any other methods in the protocol are called.

## See Also

### Controlling the Plug-in

- [`webPlugInDestroy()`](webplugindestroy().md) — Prepares the plug-in for deallocation.
- [`webPlugInStart()`](webpluginstart().md) — Tells the plug-in to start normal operation.
- [`webPlugInStop()`](webpluginstop().md) — Tells the plug-in to stop normal operation.
