---
title: "webPlugInStart()"
path: /documentation/objectivec/nsobject-swift.class/webpluginstart()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webpluginstart()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# webPlugInStart()

*Instance Method*

Tells the plug-in to start normal operation.

**Availability:** macOS

```swift
func webPlugInStart()
```

## Discussion

The plug-in usually begins its primary task (such as drawing, playing sounds, or animating) in this method. This method may be called more than once, provided that the application has already called [`webPlugInInitialize()`](webplugininitialize().md) and that each call to this method is followed later by a call to [`webPlugInStop()`](webpluginstop().md).

## See Also

### Controlling the Plug-in

- [`webPlugInDestroy()`](webplugindestroy().md) — Prepares the plug-in for deallocation.
- [`webPlugInInitialize()`](webplugininitialize().md) — Initializes the plug-in.
- [`webPlugInStop()`](webpluginstop().md) — Tells the plug-in to stop normal operation.
