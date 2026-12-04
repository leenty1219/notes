---
title: "webPlugInStop()"
path: /documentation/objectivec/nsobject-swift.class/webpluginstop()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginstop()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# webPlugInStop()

*Instance Method*

Tells the plug-in to stop normal operation.

**Availability:** macOS

```swift
func webPlugInStop()
```

## Discussion

This method may be called more than once, provided that the application has already called [`webPlugInInitialize()`](webplugininitialize().md) and that each call to this method is preceded by a call to [`webPlugInStart()`](webpluginstart().md).

## See Also

### Controlling the Plug-in

- [`webPlugInDestroy()`](webplugindestroy().md) — Prepares the plug-in for deallocation.
- [`webPlugInInitialize()`](webplugininitialize().md) — Initializes the plug-in.
- [`webPlugInStart()`](webpluginstart().md) — Tells the plug-in to start normal operation.
